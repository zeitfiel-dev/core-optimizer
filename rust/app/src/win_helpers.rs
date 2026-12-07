use std::net::UdpSocket;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use chrono::Local;
use rand::Rng;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::i18n::{tr_en, tr_en_string};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub const POWER_HIGH: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";
pub const POWER_BALANCED: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";
pub const POWER_SAVER: &str = "a1841308-3541-4fab-bc81-f71556f20b4a";

#[derive(Debug, Clone, Copy)]
pub struct DnsProviderDef {
    pub id: &'static str,
    pub name: &'static str,
    pub primary: &'static str,
    pub secondary: &'static str,
    pub tag_tr: &'static str,
    pub tag_en: &'static str,
    pub accent: &'static str,
}

pub const DNS_PROVIDERS: &[DnsProviderDef] = &[
    DnsProviderDef {
        id: "cloudflare",
        name: "Cloudflare",
        primary: "1.1.1.1",
        secondary: "1.0.0.1",
        tag_tr: "En Hızlı Global Ağ & Gizlilik",
        tag_en: "Ultra-Fast Global Network & Privacy",
        accent: "#f97316",
    },
    DnsProviderDef {
        id: "google",
        name: "Google Public DNS",
        primary: "8.8.8.8",
        secondary: "8.8.4.4",
        tag_tr: "Yüksek Kararlılık & Yaygın Erişim",
        tag_en: "High Reliability & Global Anycast",
        accent: "#38bdf8",
    },
    DnsProviderDef {
        id: "quad9",
        name: "Quad9",
        primary: "9.9.9.9",
        secondary: "149.112.112.112",
        tag_tr: "Zararlı Alan Adı & Tehdit Engelleme",
        tag_en: "Malware & Threat Blocking Security",
        accent: "#a855f7",
    },
    DnsProviderDef {
        id: "adguard",
        name: "AdGuard DNS",
        primary: "94.140.14.14",
        secondary: "94.140.15.15",
        tag_tr: "Reklam & İzleyici Engelleme",
        tag_en: "Ad & Tracker Blocking DNS",
        accent: "#22c55e",
    },
    DnsProviderDef {
        id: "opendns",
        name: "OpenDNS (Cisco)",
        primary: "208.67.222.222",
        secondary: "208.67.220.220",
        tag_tr: "Kimlik Avı & Güvenli Gezinme Koruması",
        tag_en: "Phishing & Safe Browsing Protection",
        accent: "#f59e0b",
    },
];

pub fn hidden_command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

/// Runs a subprocess without flashing a console window, with a timeout.
/// Returns `(ok, stdout, error_msg)`.
pub fn run_hidden_command(args: &[&str], timeout_secs: f64) -> (bool, String, String) {
    let Some((prog, rest)) = args.split_first() else {
        return (false, String::new(), "empty command".to_string());
    };
    let mut cmd = hidden_command(prog);
    cmd.args(rest);

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return (false, String::new(), format!("{prog}: {e}")),
    };

    let deadline = Instant::now() + Duration::from_secs_f64(timeout_secs.max(0.5));
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    let msg = tr_en_string(
                        format!("Komut zaman aşımına uğradı ({timeout_secs} sn): {prog}"),
                        format!("Command timed out ({timeout_secs}s): {prog}"),
                    );
                    return (false, String::new(), msg);
                }
                thread::sleep(Duration::from_millis(20));
            }
            Err(e) => return (false, String::new(), format!("{prog}: {e}")),
        }
    }

    match child.wait_with_output() {
        Ok(output) => {
            let out = String::from_utf8_lossy(&output.stdout).into_owned();
            let err = String::from_utf8_lossy(&output.stderr).into_owned();
            if output.status.success() {
                (true, out, String::new())
            } else {
                let code = output.status.code().unwrap_or(-1);
                let detail = if !err.trim().is_empty() {
                    err.trim().to_string()
                } else if !out.trim().is_empty() {
                    out.trim().to_string()
                } else {
                    format!("exit code {code}")
                };
                (false, out, detail)
            }
        }
        Err(e) => (false, String::new(), format!("{prog}: {e}")),
    }
}

pub fn run_hidden_output(args: &[&str], timeout_secs: f64) -> (bool, String, String) {
    let (ok, out, err) = run_hidden_command(args, timeout_secs);
    (ok, out.trim().to_string(), err)
}

pub fn get_active_power_scheme(
    fallback_guid: &str,
    fallback_name: Option<&str>,
) -> (String, String) {
    let default_name = fallback_name
        .map(str::to_string)
        .unwrap_or_else(|| tr_en("Bilinmiyor", "Unknown").to_string());
    if !cfg!(windows) {
        return (fallback_guid.to_string(), default_name);
    }
    let (ok, out, _) = run_hidden_output(&["powercfg", "/getactivescheme"], 5.0);
    if !ok || out.is_empty() {
        let name = fallback_name
            .map(str::to_string)
            .unwrap_or_else(|| tr_en("Okunamadı", "Unavailable").to_string());
        return (fallback_guid.to_string(), name);
    }
    let guid_re = Regex::new(r"([0-9a-fA-F-]{36})").expect("valid guid regex");
    let name_re = Regex::new(r"\((.+?)\)").expect("valid name regex");
    let guid = guid_re
        .captures(&out)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_ascii_lowercase())
        .unwrap_or_else(|| fallback_guid.to_string());
    let name = match guid.as_str() {
        POWER_HIGH => tr_en("Yüksek Performans", "High Performance").to_string(),
        POWER_BALANCED => tr_en("Dengeli", "Balanced").to_string(),
        POWER_SAVER => tr_en("Güç Tasarrufu", "Power Saver").to_string(),
        _ => name_re
            .captures(&out)
            .and_then(|c| c.get(1))
            .map(|m| m.as_str().trim().to_string())
            .unwrap_or_else(|| tr_en("Özel Plan", "Custom Plan").to_string()),
    };
    (guid, name)
}

pub fn set_active_power_scheme(guid: &str) -> (bool, String) {
    if !cfg!(windows) {
        return (
            false,
            tr_en(
                "Güç planı ayarı yalnızca Windows'ta desteklenir.",
                "Power plans are only supported on Windows.",
            )
            .to_string(),
        );
    }
    let trimmed = guid.trim();
    if trimmed.is_empty() {
        return (
            false,
            tr_en(
                "Geçersiz güç planı GUID değeri.",
                "Invalid power plan GUID.",
            )
            .to_string(),
        );
    }
    let (ok, _, err) = run_hidden_command(&["powercfg", "/setactive", trimmed], 6.0);
    if !ok {
        return (
            false,
            tr_en_string(
                format!("Güç planı değiştirilemedi: {err}"),
                format!("Could not switch power plan: {err}"),
            ),
        );
    }
    (true, String::new())
}

#[cfg(windows)]
pub fn read_hkcu_dword(subkey: &str, value_name: &str, default: Option<i64>) -> Option<i64> {
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let Ok(key) = hkcu.open_subkey(subkey) else {
        return default;
    };
    key.get_value::<u32, _>(value_name)
        .map(|v| v as i64)
        .or_else(|_| {
            key.get_value::<String, _>(value_name).and_then(|s| {
                s.trim()
                    .parse::<i64>()
                    .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidData, "nan"))
            })
        })
        .ok()
        .or(default)
}

#[cfg(not(windows))]
pub fn read_hkcu_dword(_subkey: &str, _value_name: &str, default: Option<i64>) -> Option<i64> {
    default
}

#[cfg(windows)]
pub fn read_hkcu_str(subkey: &str, value_name: &str, default: &str) -> String {
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let Ok(key) = hkcu.open_subkey(subkey) else {
        return default.to_string();
    };
    key.get_value::<String, _>(value_name)
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| default.to_string())
}

#[cfg(not(windows))]
pub fn read_hkcu_str(_subkey: &str, _value_name: &str, default: &str) -> String {
    default.to_string()
}

#[cfg(windows)]
pub fn read_hklm_dword(subkey: &str, value_name: &str, default: Option<i64>) -> Option<i64> {
    use winreg::RegKey;
    use winreg::enums::HKEY_LOCAL_MACHINE;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let Ok(key) = hklm.open_subkey(subkey) else {
        return default;
    };
    key.get_value::<u32, _>(value_name)
        .map(|v| v as i64)
        .ok()
        .or(default)
}

#[cfg(not(windows))]
pub fn read_hklm_dword(_subkey: &str, _value_name: &str, default: Option<i64>) -> Option<i64> {
    default
}

#[cfg(windows)]
pub fn read_hklm_str(subkey: &str, value_name: &str, default: &str) -> String {
    use winreg::RegKey;
    use winreg::enums::HKEY_LOCAL_MACHINE;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let Ok(key) = hklm.open_subkey(subkey) else {
        return default.to_string();
    };
    key.get_value::<String, _>(value_name)
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| default.to_string())
}

#[cfg(not(windows))]
pub fn read_hklm_str(_subkey: &str, _value_name: &str, default: &str) -> String {
    default.to_string()
}

#[cfg(windows)]
pub fn write_hkcu_dword(subkey: &str, value_name: &str, value: u32) -> (bool, String) {
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    match hkcu.create_subkey(subkey) {
        Ok((key, _)) => match key.set_value(value_name, &value) {
            Ok(()) => (true, String::new()),
            Err(e) => (false, format!("HKCU\\{subkey}\\{value_name}: {e}")),
        },
        Err(e) => (false, format!("HKCU\\{subkey}\\{value_name}: {e}")),
    }
}

#[cfg(not(windows))]
pub fn write_hkcu_dword(_subkey: &str, _value_name: &str, _value: u32) -> (bool, String) {
    (
        false,
        tr_en(
            "Kayıt defteri yalnızca Windows'ta desteklenir.",
            "Registry is only supported on Windows.",
        )
        .to_string(),
    )
}

#[cfg(windows)]
pub fn write_hkcu_str(subkey: &str, value_name: &str, value: &str) -> (bool, String) {
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    match hkcu.create_subkey(subkey) {
        Ok((key, _)) => match key.set_value(value_name, &value) {
            Ok(()) => (true, String::new()),
            Err(e) => (false, format!("HKCU\\{subkey}\\{value_name}: {e}")),
        },
        Err(e) => (false, format!("HKCU\\{subkey}\\{value_name}: {e}")),
    }
}

#[cfg(not(windows))]
pub fn write_hkcu_str(_subkey: &str, _value_name: &str, _value: &str) -> (bool, String) {
    (
        false,
        tr_en(
            "Kayıt defteri yalnızca Windows'ta desteklenir.",
            "Registry is only supported on Windows.",
        )
        .to_string(),
    )
}

pub fn is_valid_ipv4(ip: &str) -> bool {
    let parts: Vec<&str> = ip.trim().split('.').collect();
    if parts.len() != 4 {
        return false;
    }
    parts.iter().all(|p| {
        !p.is_empty()
            && p.len() <= 3
            && p.chars().all(|c| c.is_ascii_digit())
            && p.parse::<u8>().is_ok()
    })
}

pub fn identify_dns_provider(servers: &[String]) -> (String, String) {
    let norm: Vec<&str> = servers
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    let Some(&primary) = norm.first() else {
        return (
            "dhcp".to_string(),
            tr_en("Otomatik (DHCP / ISS)", "Automatic (DHCP / ISP)").to_string(),
        );
    };
    for prov in DNS_PROVIDERS {
        if primary == prov.primary || primary == prov.secondary {
            return (prov.id.to_string(), prov.name.to_string());
        }
    }
    (
        "custom".to_string(),
        tr_en("Özel / ISS DNS", "Custom / ISP DNS").to_string(),
    )
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkDnsInfo {
    pub ok: bool,
    pub adapter_name: String,
    pub adapter_description: String,
    pub connection_type: String,
    pub interface_index: i64,
    pub interface_guid: String,
    pub link_speed: String,
    pub servers: Vec<String>,
    pub is_dhcp: bool,
    pub provider_id: String,
    pub provider_name: String,
    pub error: String,
}

impl NetworkDnsInfo {
    fn fallback(err: String) -> Self {
        Self {
            ok: false,
            adapter_name: String::new(),
            adapter_description: String::new(),
            connection_type: tr_en("Ağ Bağlantısı", "Network").to_string(),
            interface_index: 0,
            interface_guid: String::new(),
            link_speed: String::new(),
            servers: Vec::new(),
            is_dhcp: true,
            provider_id: "dhcp".to_string(),
            provider_name: tr_en("Otomatik (DHCP / ISS)", "Automatic (DHCP / ISP)").to_string(),
            error: err,
        }
    }
}

pub fn get_active_network_dns() -> NetworkDnsInfo {
    if !cfg!(windows) {
        return NetworkDnsInfo::fallback(
            tr_en(
                "DNS tespiti yalnızca Windows'ta desteklenir.",
                "DNS detection is only supported on Windows.",
            )
            .to_string(),
        );
    }

    let ps = concat!(
        "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; ",
        "$route = Get-NetRoute -DestinationPrefix '0.0.0.0/0' -ErrorAction SilentlyContinue | ",
        "Sort-Object RouteMetric, InterfaceMetric | Select-Object -First 1; ",
        "$adapter = $null; ",
        "if ($route) { $adapter = Get-NetAdapter -InterfaceIndex $route.InterfaceIndex -ErrorAction SilentlyContinue }; ",
        "if (-not $adapter) { $adapter = Get-NetAdapter -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'Up' -and $_.HardwareInterface } | Select-Object -First 1 }; ",
        "if (-not $adapter) { $adapter = Get-NetAdapter -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'Up' } | Select-Object -First 1 }; ",
        "if (-not $adapter) { '{}' } else { ",
        "$dns = (Get-DnsClientServerAddress -InterfaceIndex $adapter.ifIndex -AddressFamily IPv4 -ErrorAction SilentlyContinue).ServerAddresses; ",
        "$guid = [string]$adapter.InterfaceGuid; ",
        "$regPath = \"HKLM:\\SYSTEM\\CurrentControlSet\\Services\\Tcpip\\Parameters\\Interfaces\\$guid\"; ",
        "$staticNs = ''; try { $staticNs = [string](Get-ItemProperty -Path $regPath -Name NameServer -ErrorAction SilentlyContinue).NameServer } catch {}; ",
        "@{ name=[string]$adapter.Name; desc=[string]$adapter.InterfaceDescription; ifIndex=[int]$adapter.ifIndex; ",
        "guid=$guid; media=[string]$adapter.MediaType; phys=[string]$adapter.PhysicalMediaType; speed=[string]$adapter.LinkSpeed; ",
        "servers=@($dns); staticNs=$staticNs } | ConvertTo-Json -Compress }"
    );
    let (ok, out, err) = run_hidden_output(&["powershell", "-NoProfile", "-Command", ps], 10.0);
    if !ok || out.is_empty() {
        return NetworkDnsInfo::fallback(if !err.is_empty() {
            err
        } else {
            tr_en(
                "Aktif ağ bağdaştırıcısı okunamadı.",
                "Could not detect active network adapter.",
            )
            .to_string()
        });
    }
    let raw: Value = match serde_json::from_str(&out) {
        Ok(v) => v,
        Err(e) => return NetworkDnsInfo::fallback(e.to_string()),
    };
    let adapter_name = raw
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if adapter_name.is_empty() {
        return NetworkDnsInfo::fallback(
            tr_en(
                "İnternete bağlı aktif ağ bağdaştırıcısı bulunamadı.",
                "No active internet network adapter found.",
            )
            .to_string(),
        );
    }
    let adapter_desc = raw
        .get("desc")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let media_blob = format!(
        "{} {} {} {}",
        adapter_name,
        adapter_desc,
        raw.get("media").and_then(Value::as_str).unwrap_or(""),
        raw.get("phys").and_then(Value::as_str).unwrap_or("")
    )
    .to_ascii_lowercase();
    let conn_type = if ["wi-fi", "wifi", "wireless", "802.11", "wlan"]
        .iter()
        .any(|k| media_blob.contains(k))
    {
        "Wi-Fi".to_string()
    } else {
        "Ethernet".to_string()
    };

    let mut servers = Vec::new();
    match raw.get("servers") {
        Some(Value::String(s)) => {
            let trimmed = s.trim();
            if is_valid_ipv4(trimmed) {
                servers.push(trimmed.to_string());
            }
        }
        Some(Value::Array(arr)) => {
            for item in arr {
                if let Some(s) = item.as_str() {
                    let trimmed = s.trim();
                    if is_valid_ipv4(trimmed) {
                        servers.push(trimmed.to_string());
                    }
                }
            }
        }
        _ => {}
    }

    let static_ns = raw
        .get("staticNs")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let is_dhcp = static_ns.is_empty();
    let (provider_id, provider_name) = if is_dhcp {
        (
            "dhcp".to_string(),
            tr_en("Otomatik (DHCP / ISS)", "Automatic (DHCP / ISP)").to_string(),
        )
    } else {
        identify_dns_provider(&servers)
    };

    NetworkDnsInfo {
        ok: true,
        adapter_name,
        adapter_description: adapter_desc,
        connection_type: conn_type,
        interface_index: raw.get("ifIndex").and_then(Value::as_i64).unwrap_or(0),
        interface_guid: raw
            .get("guid")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        link_speed: raw
            .get("speed")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        servers,
        is_dhcp,
        provider_id,
        provider_name,
        error: String::new(),
    }
}

fn build_dns_query_packet(domain: &str) -> (u16, Vec<u8>) {
    let tx_id: u16 = rand::thread_rng().gen_range(1..=65535);
    let mut pkt = Vec::with_capacity(64);
    pkt.extend_from_slice(&tx_id.to_be_bytes());
    pkt.extend_from_slice(&0x0100u16.to_be_bytes()); // standard query, RD=1
    pkt.extend_from_slice(&1u16.to_be_bytes()); // QDCOUNT=1
    pkt.extend_from_slice(&0u16.to_be_bytes());
    pkt.extend_from_slice(&0u16.to_be_bytes());
    pkt.extend_from_slice(&0u16.to_be_bytes());
    for part in domain.trim_matches('.').split('.') {
        if !part.is_empty() {
            let bytes = part.as_bytes();
            pkt.push(bytes.len() as u8);
            pkt.extend_from_slice(bytes);
        }
    }
    pkt.push(0);
    pkt.extend_from_slice(&1u16.to_be_bytes()); // QTYPE=A
    pkt.extend_from_slice(&1u16.to_be_bytes()); // QCLASS=IN
    (tx_id, pkt)
}

pub fn measure_dns_query_ms(server_ip: &str, domain: &str, timeout_sec: f64) -> Option<f64> {
    if !is_valid_ipv4(server_ip) {
        return None;
    }
    let (tx_id, pkt) = build_dns_query_packet(domain);
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    let _ = sock.set_read_timeout(Some(Duration::from_secs_f64(timeout_sec)));
    let _ = sock.set_write_timeout(Some(Duration::from_secs_f64(timeout_sec)));
    let t0 = Instant::now();
    sock.send_to(&pkt, format!("{server_ip}:53")).ok()?;
    let mut buf = [0u8; 512];
    let (n, _) = sock.recv_from(&mut buf).ok()?;
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
    if n >= 12 && u16::from_be_bytes([buf[0], buf[1]]) == tx_id {
        Some((elapsed_ms * 10.0).round() / 10.0)
    } else {
        None
    }
}

pub fn benchmark_dns_providers(domains: &[&str], timeout_sec: f64, current_dns_ip: &str) -> Value {
    let domains_vec: Vec<String> = domains.iter().map(|s| (*s).to_string()).collect();
    let cur_ip = current_dns_ip.to_string();

    let cur_handle = if !cur_ip.is_empty() && is_valid_ipv4(&cur_ip) {
        let doms = domains_vec.clone();
        let ip = cur_ip.clone();
        Some(thread::spawn(move || {
            let vals: Vec<f64> = doms
                .iter()
                .take(2)
                .filter_map(|d| measure_dns_query_ms(&ip, d, timeout_sec))
                .collect();
            if vals.is_empty() {
                None
            } else {
                let avg = vals.iter().sum::<f64>() / vals.len() as f64;
                Some((avg * 10.0).round() / 10.0)
            }
        }))
    } else {
        None
    };

    let handles: Vec<_> = DNS_PROVIDERS
        .iter()
        .copied()
        .map(|prov| {
            let doms = domains_vec.clone();
            thread::spawn(move || {
                let mut samples = Vec::new();
                for d in &doms {
                    if let Some(ms) = measure_dns_query_ms(prov.primary, d, timeout_sec) {
                        samples.push(ms);
                    }
                }
                let sec_dom = doms.first().map(String::as_str).unwrap_or("google.com");
                let sec_ms = measure_dns_query_ms(prov.secondary, sec_dom, timeout_sec);
                let total_tries = doms.len().max(1);
                let success_rate =
                    ((samples.len() as f64 / total_tries as f64) * 100.0).round() as i64;
                let reachable = !samples.is_empty();
                let (avg_ms, min_ms, max_ms) = if reachable {
                    samples.sort_by(|a, b| a.total_cmp(b));
                    let avg = samples.iter().sum::<f64>() / samples.len() as f64;
                    (
                        Some((avg * 10.0).round() / 10.0),
                        Some((samples[0] * 10.0).round() / 10.0),
                        Some((samples[samples.len() - 1] * 10.0).round() / 10.0),
                    )
                } else {
                    (None, None, None)
                };
                json!({
                    "id": prov.id,
                    "name": prov.name,
                    "primary": prov.primary,
                    "secondary": prov.secondary,
                    "tagline": tr_en(prov.tag_tr, prov.tag_en),
                    "accent": prov.accent,
                    "avg_ms": avg_ms,
                    "min_ms": min_ms,
                    "max_ms": max_ms,
                    "secondary_ms": sec_ms,
                    "success_rate": success_rate,
                    "reachable": reachable,
                    "rank": 99,
                    "badge": "",
                })
            })
        })
        .collect();

    let mut results: Vec<Value> = handles.into_iter().filter_map(|h| h.join().ok()).collect();
    let current_avg_ms = cur_handle.and_then(|h| h.join().ok()).flatten();

    results.sort_by(|a, b| {
        let ra = if a["reachable"].as_bool().unwrap_or(false) {
            0
        } else {
            1
        };
        let rb = if b["reachable"].as_bool().unwrap_or(false) {
            0
        } else {
            1
        };
        let ma = a["avg_ms"].as_f64().unwrap_or(9999.0);
        let mb = b["avg_ms"].as_f64().unwrap_or(9999.0);
        let sa = -a["success_rate"].as_i64().unwrap_or(0);
        let sb = -b["success_rate"].as_i64().unwrap_or(0);
        (ra, ma.to_bits(), sa).cmp(&(rb, mb.to_bits(), sb))
    });

    for (idx, row) in results.iter_mut().enumerate() {
        let rank = idx + 1;
        row["rank"] = json!(rank);
        let badge = if !row["reachable"].as_bool().unwrap_or(false) {
            tr_en("Erişilemedi", "Unreachable").to_string()
        } else if rank == 1 {
            tr_en("🏆 En Hızlı #1", "🏆 Fastest #1").to_string()
        } else if rank == 2 {
            tr_en("🥈 2. En Hızlı", "🥈 #2 Fastest").to_string()
        } else {
            format!("#{rank}")
        };
        row["badge"] = json!(badge);
    }

    let fastest = results
        .iter()
        .find(|r| r["reachable"].as_bool().unwrap_or(false))
        .cloned();
    let fastest_id = fastest
        .as_ref()
        .and_then(|f| f["id"].as_str())
        .unwrap_or("")
        .to_string();
    let runner_up = results
        .iter()
        .find(|r| {
            r["reachable"].as_bool().unwrap_or(false)
                && !fastest_id.is_empty()
                && r["id"].as_str() != Some(fastest_id.as_str())
        })
        .cloned();

    json!({
        "ok": true,
        "results": results,
        "fastest": fastest,
        "runner_up": runner_up,
        "current_dns_ip": current_dns_ip,
        "current_avg_ms": current_avg_ms,
        "tested_domains": domains_vec,
        "tested_at": Local::now().format("%H:%M:%S").to_string(),
    })
}

#[cfg(windows)]
pub fn is_windows_admin() -> bool {
    // SAFETY: IsUserAnAdmin is a standard Win32 Shell32 API taking no arguments.
    unsafe { windows_sys::Win32::UI::Shell::IsUserAnAdmin() != 0 }
}

#[cfg(not(windows))]
pub fn is_windows_admin() -> bool {
    false
}

#[cfg(windows)]
pub fn shell_execute_elevated(file: &str, params: &str, show_cmd: i32) -> bool {
    use std::os::windows::ffi::OsStrExt;
    let to_wide = |s: &str| -> Vec<u16> {
        std::ffi::OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    };
    let verb = to_wide("runas");
    let file_w = to_wide(file);
    let params_w = to_wide(params);
    // SAFETY: Null-terminated UTF-16 pointers live across the synchronous ShellExecuteW call.
    let rc = unsafe {
        windows_sys::Win32::UI::Shell::ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file_w.as_ptr(),
            params_w.as_ptr(),
            std::ptr::null(),
            show_cmd,
        )
    };
    (rc as isize) > 32
}

#[cfg(not(windows))]
pub fn shell_execute_elevated(_file: &str, _params: &str, _show_cmd: i32) -> bool {
    false
}

pub fn apply_windows_dns(
    adapter_name: &str,
    servers: Option<&[String]>,
    set_auto: bool,
) -> (bool, String) {
    if !cfg!(windows) {
        return (
            false,
            tr_en(
                "DNS ayarı yalnızca Windows'ta desteklenir.",
                "DNS configuration is only supported on Windows.",
            )
            .to_string(),
        );
    }
    let clean_adapter = adapter_name.trim().replace(['"', '\''], "");
    if clean_adapter.is_empty() {
        return (
            false,
            tr_en(
                "Aktif ağ bağdaştırıcısı bulunamadı.",
                "Active network adapter not found.",
            )
            .to_string(),
        );
    }
    let mut clean_servers = Vec::new();
    if !set_auto {
        if let Some(list) = servers {
            for ip in list {
                let s = ip.trim().to_string();
                if is_valid_ipv4(&s) && !clean_servers.contains(&s) {
                    clean_servers.push(s);
                }
            }
        }
        if clean_servers.is_empty() {
            return (
                false,
                tr_en(
                    "Geçerli IPv4 DNS adresi belirtilmedi.",
                    "No valid IPv4 DNS addresses provided.",
                )
                .to_string(),
            );
        }
    }

    let name_arg = format!("name={clean_adapter}");
    let (direct_ok, direct_err) = if set_auto {
        let (ok1, _, err1) = run_hidden_command(
            &[
                "netsh",
                "interface",
                "ipv4",
                "set",
                "dnsservers",
                &name_arg,
                "source=dhcp",
            ],
            10.0,
        );
        (ok1, err1)
    } else {
        let addr0 = format!("address={}", clean_servers[0]);
        let (ok1, _, err1) = run_hidden_command(
            &[
                "netsh",
                "interface",
                "ipv4",
                "set",
                "dnsservers",
                &name_arg,
                "source=static",
                &addr0,
                "validate=no",
            ],
            10.0,
        );
        if ok1 && clean_servers.len() > 1 {
            let addr1 = format!("address={}", clean_servers[1]);
            let _ = run_hidden_command(
                &[
                    "netsh",
                    "interface",
                    "ipv4",
                    "add",
                    "dnsservers",
                    &name_arg,
                    &addr1,
                    "index=2",
                    "validate=no",
                ],
                10.0,
            );
        }
        (ok1, err1)
    };

    if direct_ok {
        let _ = run_hidden_command(&["ipconfig", "/flushdns"], 8.0);
        let msg = if set_auto {
            tr_en_string(
                format!(
                    "'{clean_adapter}' otomatik (DHCP) DNS moduna alındı ve DNS önbelleği yenilendi."
                ),
                format!("'{clean_adapter}' reset to Automatic (DHCP) DNS and cache flushed."),
            )
        } else {
            let joined = clean_servers.join(", ");
            tr_en_string(
                format!("'{clean_adapter}' DNS → {joined} uygulandı ve DNS önbelleği yenilendi."),
                format!("Applied DNS {joined} to '{clean_adapter}' and flushed cache."),
            )
        };
        return (true, msg);
    }

    let low_err = direct_err.to_lowercase();
    let needs_uac = [
        "elevation",
        "administrator",
        "yönetici",
        "yonetici",
        "access is denied",
        "erişim",
        "erisim",
        "run as",
    ]
    .iter()
    .any(|tok| low_err.contains(tok))
        || !is_windows_admin();

    if needs_uac {
        let ps_adapter = clean_adapter.replace('\'', "''");
        let ps_cmd = if set_auto {
            format!(
                "Set-DnsClientServerAddress -InterfaceAlias '{ps_adapter}' -ResetServerAddresses; ipconfig /flushdns"
            )
        } else {
            let arr_lit = clean_servers
                .iter()
                .take(2)
                .map(|ip| format!("'{ip}'"))
                .collect::<Vec<_>>()
                .join(",");
            format!(
                "Set-DnsClientServerAddress -InterfaceAlias '{ps_adapter}' -ServerAddresses @({arr_lit}); ipconfig /flushdns"
            )
        };
        let params = format!("-NoProfile -WindowStyle Hidden -Command \"{ps_cmd}\"");
        if !shell_execute_elevated("powershell.exe", &params, 0) {
            return (
                false,
                tr_en(
                    "DNS değişikliği için yönetici (UAC) onayı iptal edildi.",
                    "Administrator (UAC) approval was cancelled for DNS change.",
                )
                .to_string(),
            );
        }
        for _ in 0..10 {
            thread::sleep(Duration::from_millis(350));
            let cur = get_active_network_dns();
            if cur.ok {
                if set_auto && cur.is_dhcp {
                    return (
                        true,
                        tr_en_string(
                            format!(
                                "'{clean_adapter}' otomatik (DHCP) DNS moduna alındı ve DNS önbelleği yenilendi."
                            ),
                            format!(
                                "'{clean_adapter}' reset to Automatic (DHCP) DNS and cache flushed."
                            ),
                        ),
                    );
                }
                if !set_auto
                    && !cur.is_dhcp
                    && cur.servers.first().map(String::as_str) == Some(clean_servers[0].as_str())
                {
                    let joined = clean_servers.join(", ");
                    return (
                        true,
                        tr_en_string(
                            format!(
                                "'{clean_adapter}' DNS → {joined} uygulandı ve DNS önbelleği yenilendi."
                            ),
                            format!("Applied DNS {joined} to '{clean_adapter}' and flushed cache."),
                        ),
                    );
                }
            }
        }
        return (
            false,
            tr_en(
                "DNS değişikliği doğrulanamadı — yönetici onayı reddedilmiş veya ağ bağdaştırıcısı değişmiş olabilir.",
                "Could not verify DNS change — UAC prompt may have been declined or adapter changed.",
            )
            .to_string(),
        );
    }

    (
        false,
        tr_en_string(
            format!("DNS değiştirilemedi: {direct_err}"),
            format!("Could not update DNS: {direct_err}"),
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipv4_validation() {
        assert!(is_valid_ipv4("1.1.1.1"));
        assert!(is_valid_ipv4("255.0.10.42"));
        assert!(!is_valid_ipv4("256.1.1.1"));
        assert!(!is_valid_ipv4("1.1.1"));
        assert!(!is_valid_ipv4("abc"));
    }

    #[test]
    fn provider_identification() {
        let (id, name) = identify_dns_provider(&["1.1.1.1".to_string()]);
        assert_eq!(id, "cloudflare");
        assert_eq!(name, "Cloudflare");
        let (id2, _) = identify_dns_provider(&[]);
        assert_eq!(id2, "dhcp");
    }
}
