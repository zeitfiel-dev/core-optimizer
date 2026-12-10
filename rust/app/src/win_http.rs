//! Native Windows WinHTTP (`winhttp.dll`) HTTP/HTTPS client.
//! Avoids spawning hidden PowerShell processes for API calls (faster, zero temp files,
//! respects system TLS/proxy settings, and eliminates Defender ML PowerShell web heuristics).

use url::Url;

#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub status: u16,
    pub body: String,
}

#[cfg(windows)]
struct WinHttpHandle(*mut core::ffi::c_void);

#[cfg(windows)]
impl Drop for WinHttpHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: Valid HINTERNET handle acquired from WinHTTP APIs.
            unsafe {
                windows_sys::Win32::Networking::WinHttp::WinHttpCloseHandle(self.0);
            }
        }
    }
}

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// Performs a synchronous HTTP/HTTPS request using Microsoft's native WinHTTP API.
/// Returns `Ok(HttpResponse { status, body })` for any HTTP status (including 4xx/5xx so callers
/// can read JSON error payloads), or `Err((code, detail))` on transport/timeout failure.
#[cfg(windows)]
pub fn http_request(
    method: &str,
    raw_url: &str,
    headers: &[(&str, &str)],
    body_bytes: Option<&[u8]>,
    timeout_ms: i32,
) -> Result<HttpResponse, (u16, String)> {
    use windows_sys::Win32::Foundation::GetLastError;
    use windows_sys::Win32::Networking::WinHttp::{
        WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_ADDREQ_FLAG_ADD, WINHTTP_ADDREQ_FLAG_REPLACE,
        WINHTTP_FLAG_SECURE, WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
        WinHttpAddRequestHeaders, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
        WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
        WinHttpSendRequest, WinHttpSetTimeouts,
    };

    let parsed = Url::parse(raw_url).map_err(|e| (0, format!("Invalid URL: {e}")))?;
    let is_https = match parsed.scheme() {
        "https" => true,
        "http" => false,
        other => return Err((0, format!("Unsupported URL scheme: {other}"))),
    };
    let host = parsed
        .host_str()
        .ok_or_else(|| (0, "Missing host in URL".to_string()))?;
    let port = parsed
        .port_or_known_default()
        .unwrap_or(if is_https { 443 } else { 80 });
    let mut path_and_query = parsed.path().to_string();
    if path_and_query.is_empty() {
        path_and_query.push('/');
    }
    if let Some(q) = parsed.query() {
        path_and_query.push('?');
        path_and_query.push_str(q);
    }

    let agent_w = to_wide_null("CoreOptimizer/0.1.0");
    let host_w = to_wide_null(host);
    let verb_w = to_wide_null(method);
    let path_w = to_wide_null(&path_and_query);

    // SAFETY: Standard WinHTTP synchronous session -> connection -> request lifecycle.
    // All handles are wrapped in RAII `WinHttpHandle` guards so they close cleanly on every exit path.
    unsafe {
        let session_raw = WinHttpOpen(
            agent_w.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            std::ptr::null(),
            std::ptr::null(),
            0,
        );
        if session_raw.is_null() {
            return Err((0, format!("WinHttpOpen failed ({})", GetLastError())));
        }
        let session = WinHttpHandle(session_raw);

        let _ = WinHttpSetTimeouts(
            session.0,
            timeout_ms.min(10_000),
            timeout_ms.min(10_000),
            timeout_ms,
            timeout_ms,
        );

        let conn_raw = WinHttpConnect(session.0, host_w.as_ptr(), port, 0);
        if conn_raw.is_null() {
            return Err((0, format!("WinHttpConnect failed ({})", GetLastError())));
        }
        let conn = WinHttpHandle(conn_raw);

        let req_flags = if is_https { WINHTTP_FLAG_SECURE } else { 0 };
        let req_raw = WinHttpOpenRequest(
            conn.0,
            verb_w.as_ptr(),
            path_w.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            req_flags,
        );
        if req_raw.is_null() {
            return Err((0, format!("WinHttpOpenRequest failed ({})", GetLastError())));
        }
        let req = WinHttpHandle(req_raw);

        for (k, v) in headers {
            if k.trim().is_empty() || v.trim().is_empty() {
                continue;
            }
            let line = format!("{}: {}\r\n", k.trim(), v.trim());
            let line_w = to_wide_null(&line);
            let _ = WinHttpAddRequestHeaders(
                req.0,
                line_w.as_ptr(),
                u32::MAX,
                WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE,
            );
        }

        let (body_ptr, body_len) = match body_bytes {
            Some(b) if !b.is_empty() => (b.as_ptr() as *mut core::ffi::c_void, b.len() as u32),
            _ => (std::ptr::null_mut(), 0),
        };

        let sent = WinHttpSendRequest(req.0, std::ptr::null(), 0, body_ptr, body_len, body_len, 0);
        if sent == 0 {
            let err = GetLastError();
            if err == 12002 {
                return Err((408, "TIMEOUT".into()));
            }
            return Err((0, format!("WinHttpSendRequest failed ({err})")));
        }

        let recvd = WinHttpReceiveResponse(req.0, std::ptr::null_mut());
        if recvd == 0 {
            let err = GetLastError();
            if err == 12002 {
                return Err((408, "TIMEOUT".into()));
            }
            return Err((0, format!("WinHttpReceiveResponse failed ({err})")));
        }

        let mut status_code: u32 = 0;
        let mut status_size: u32 = std::mem::size_of::<u32>() as u32;
        let _ = WinHttpQueryHeaders(
            req.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            std::ptr::null(),
            (&mut status_code as *mut u32).cast(),
            &mut status_size,
            std::ptr::null_mut(),
        );

        let mut out_bytes: Vec<u8> = Vec::new();
        const MAX_RESPONSE_BYTES: usize = 2 * 1024 * 1024; // 2 MB cap
        loop {
            let mut avail: u32 = 0;
            if WinHttpQueryDataAvailable(req.0, &mut avail) == 0 || avail == 0 {
                break;
            }
            let to_read = (avail as usize).min(64 * 1024);
            let mut chunk = vec![0u8; to_read];
            let mut read_len: u32 = 0;
            if WinHttpReadData(
                req.0,
                chunk.as_mut_ptr().cast(),
                to_read as u32,
                &mut read_len,
            ) == 0
                || read_len == 0
            {
                break;
            }
            out_bytes.extend_from_slice(&chunk[..read_len as usize]);
            if out_bytes.len() >= MAX_RESPONSE_BYTES {
                break;
            }
        }

        let body = String::from_utf8_lossy(&out_bytes).trim().to_string();
        Ok(HttpResponse {
            status: status_code as u16,
            body,
        })
    }
}

#[cfg(not(windows))]
pub fn http_request(
    _method: &str,
    _raw_url: &str,
    _headers: &[(&str, &str)],
    _body_bytes: Option<&[u8]>,
    _timeout_ms: i32,
) -> Result<HttpResponse, (u16, String)> {
    Err((0, "Windows only.".into()))
}
