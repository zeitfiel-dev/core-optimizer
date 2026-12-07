use std::io::Write;
use std::net::Ipv4Addr;
use std::process::Stdio;
use std::thread;
use std::time::{Duration, Instant};

use chrono::Local;
use serde_json::{Map, Value, json};

use crate::backup_manager::{
    create_backup_snapshot, list_backup_snapshots, mark_snapshot_reverted,
};
use crate::i18n::{tr_en, tr_en_string};
use crate::win_helpers::{
    get_active_network_dns, hidden_command, is_windows_admin, read_hklm_dword,
    shell_execute_elevated,
};

const MMCSS_SUBKEY: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile";
const TCPIP_INTERFACES_PREFIX: &str =
    r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces";

#[derive(Debug, Clone, Copy)]
pub struct PingTargetDef {
    pub provider_id: &'static str,
    pub name: &'static str,
    pub ip: &'static str,
    pub region_tr: &'static str,
    pub region_en: &'static str,
}

pub const PING_TARGETS: &[PingTargetDef] = &[
    PingTargetDef {
        provider_id: "cloudflare",
        name: "Cloudflare",
        ip: "1.1.1.1",
        region_tr: "Global Anycast",
        region_en: "Global Anycast",
    },
    PingTargetDef {
        provider_id: "google",
        name: "Google Public DNS",
        ip: "8.8.8.8",
        region_tr: "Global Anycast",
        region_en: "Global Anycast",
    },
    PingTargetDef {
        provider_id: "quad9",
        name: "Quad9",
        ip: "9.9.9.9",
        region_tr: "Global Güvenlik Anycast",
        region_en: "Global Security Anycast",
    },
    PingTargetDef {
        provider_id: "adguard",
        name: "AdGuard DNS",
        ip: "94.140.14.14",
        region_tr: "Avrupa / Global Anycast",
        region_en: "Europe / Global Anycast",
    },
    PingTargetDef {
        provider_id: "opendns",
        name: "OpenDNS (Cisco)",
        ip: "208.67.222.222",
        region_tr: "Global Anycast",
        region_en: "Global Anycast",
    },
    PingTargetDef {
        provider_id: "",
        name: "Lumen / Level3",
        ip: "4.2.2.1",
        region_tr: "Avrupa / Global Omurga",
        region_en: "Europe / Global Backbone",
    },
];

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

#[cfg(windows)]
pub fn icmp_ping_once(ip: Ipv4Addr, timeout_ms: u32) -> Option<f64> {
    use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        ICMP_ECHO_REPLY, IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho,
    };

    // SAFETY: Standard Win32 IcmpCreateFile/IcmpSendEcho/IcmpCloseHandle call with owned buffers.
    unsafe {
        let handle = IcmpCreateFile();
        if handle.is_null() || handle == INVALID_HANDLE_VALUE {
            return None;
        }
        let dest_addr = u32::from_ne_bytes(ip.octets());
        let payload: &[u8] = b"CoreOptPing00001";
        let mut reply_buf = [0u8; 256];
        let t0 = Instant::now();
        let count = IcmpSendEcho(
            handle,
            dest_addr,
            payload.as_ptr().cast(),
            payload.len() as u16,
            std::ptr::null(),
            reply_buf.as_mut_ptr().cast(),
            reply_buf.len() as u32,
            timeout_ms,
        );
        let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
        let _ = IcmpCloseHandle(handle);

        if count == 0 {
            return None;
        }
        let reply = std::ptr::read_unaligned(reply_buf.as_ptr().cast::<ICMP_ECHO_REPLY>());
        if reply.Status != 0 {
            return None;
        }
        let measured = if elapsed_ms.is_finite() && elapsed_ms > 0.05 {
            elapsed_ms
        } else {
            reply.RoundTripTime as f64
        };
        Some(round1(measured))
    }
}

#[cfg(not(windows))]
pub fn icmp_ping_once(_ip: Ipv4Addr, _timeout_ms: u32) -> Option<f64> {
    None
}

#[derive(Debug, Clone, PartialEq)]
pub struct PingStats {
    pub sent: usize,
    pub received: usize,
    pub lost: usize,
    pub loss_pct: f64,
    pub avg_ms: Option<f64>,
    pub min_ms: Option<f64>,
    pub max_ms: Option<f64>,
    pub jitter_ms: Option<f64>,
}

pub fn compute_ping_stats(samples: &[Option<f64>]) -> PingStats {
    let sent = samples.len();
    let valid: Vec<f64> = samples.iter().filter_map(|x| *x).collect();
    let received = valid.len();
    let lost = sent.saturating_sub(received);
    let loss_pct = if sent > 0 {
        round1((lost as f64 / sent as f64) * 100.0)
    } else {
        100.0
    };
    if valid.is_empty() {
        return PingStats {
            sent,
            received,
            lost,
            loss_pct,
            avg_ms: None,
            min_ms: None,
            max_ms: None,
            jitter_ms: None,
        };
    }
    let avg = round1(valid.iter().sum::<f64>() / valid.len() as f64);
    let min_v = valid.iter().copied().fold(f64::INFINITY, f64::min);
    let max_v = valid.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let jitter = if valid.len() >= 2 {
        let diffs: f64 = valid.windows(2).map(|w| (w[1] - w[0]).abs()).sum();
        round1(diffs / (valid.len() - 1) as f64)
    } else {
        0.0
    };
    PingStats {
        sent,
        received,
        lost,
        loss_pct,
        avg_ms: Some(avg),
        min_ms: Some(round1(min_v)),
        max_ms: Some(round1(max_v)),
        jitter_ms: Some(jitter),
    }
}

pub fn classify_ping_grade(
    ok: bool,
    avg_ms: Option<f64>,
    jitter_ms: Option<f64>,
    loss_pct: f64,
) -> (&'static str, String, String) {
    if !ok || avg_ms.is_none() {
        return (
            "bad",
            tr_en("Erişilemedi", "Unreachable").to_string(),
            tr_en(
                "Sunucu ICMP yankı paketlerine yanıt vermedi.",
                "Target did not respond to ICMP echo probes.",
            )
            .to_string(),
        );
    }
    let avg = avg_ms.unwrap_or(999.0);
    let jit = jitter_ms.unwrap_or(99.0);
    if loss_pct >= 3.0 || avg > 75.0 || jit > 15.0 {
        (
            "bad",
            tr_en("Yüksek Gecikme / Dalgalı", "High Latency / Unstable").to_string(),
            tr_en_string(
                format!(
                    "Ortalama {avg} ms ping, {jit} ms jitter ve %{loss_pct} paket kaybı tespit edildi. Rekabetçi oyunlarda takılma yaşanabilir."
                ),
                format!(
                    "Measured {avg} ms average ping, {jit} ms jitter, and {loss_pct}% packet loss. Competitive gaming may feel unstable."
                ),
            ),
        )
    } else if loss_pct > 0.0 || avg > 35.0 || jit > 5.0 {
        (
            "warn",
            tr_en("Orta (Kabul Edilebilir)", "Moderate (Acceptable)").to_string(),
            tr_en_string(
                format!(
                    "Ortalama {avg} ms ping ve {jit} ms jitter ile günlük kullanım ve çoğu oyun için dengeli bağlantı."
                ),
                format!(
                    "Average {avg} ms ping and {jit} ms jitter — balanced for daily browsing and most online games."
                ),
            ),
        )
    } else {
        (
            "good",
            tr_en("Mükemmel (Oyun & Yayın Hazır)", "Excellent (Gaming Ready)").to_string(),
            tr_en_string(
                format!(
                    "Düşük {avg} ms ping, kararlı {jit} ms jitter ve %0 paket kaybı — rekabetçi oyun ve akıcı yayın için ideal."
                ),
                format!(
                    "Low {avg} ms ping, rock-solid {jit} ms jitter, and 0% packet loss — ideal for competitive gaming and streaming."
                ),
            ),
        )
    }
}

pub fn classify_bufferbloat(delta_ms: f64) -> (&'static str, &'static str, String, String) {
    if delta_ms < 5.0 {
        (
            "good",
            "A+",
            tr_en("Mükemmel (Bufferbloat Yok)", "Excellent (No Bufferbloat)").to_string(),
            tr_en_string(
                format!(
                    "Ağ yük altında yalnızca +{delta_ms} ms gecikme artışı gösterdi. Hattınız oyun ve indirme sırasında son derece stabil."
                ),
                format!(
                    "Latency rose by only +{delta_ms} ms under load. Your connection stays rock-solid even during heavy transfers."
                ),
            ),
        )
    } else if delta_ms < 15.0 {
        (
            "good",
            "A",
            tr_en("Çok İyi (Düşük Yük Şişmesi)", "Very Good (Minimal Swell)").to_string(),
            tr_en_string(
                format!(
                    "Yük altında +{delta_ms} ms artış çok düşük düzeyde. Çevrimiçi oyun ve sesli sohbet akıcı kalır."
                ),
                format!(
                    "Only +{delta_ms} ms increase under load — online gaming and voice chat remain smooth."
                ),
            ),
        )
    } else if delta_ms < 30.0 {
        (
            "good",
            "B",
            tr_en("İyi (Hafif Yük Artışı)", "Good (Slight Swell)").to_string(),
            tr_en_string(
                format!(
                    "Yük altında +{delta_ms} ms artış gözlendi. Çoğu kullanım için iyi; ağır indirmelerde hafif ping artışı olabilir."
                ),
                format!(
                    "Latency rose by +{delta_ms} ms under load — good overall, with slight ping rise during heavy downloads."
                ),
            ),
        )
    } else if delta_ms < 60.0 {
        (
            "warn",
            "C",
            tr_en("Orta Bufferbloat", "Moderate Bufferbloat").to_string(),
            tr_en_string(
                format!(
                    "Yük altında +{delta_ms} ms gecikme şişmesi var. Oyun oynarken arka plan indirmelerini duraklatmak pingi belirgin düşürür."
                ),
                format!(
                    "Latency swelled by +{delta_ms} ms under load. Pausing background downloads while gaming will notably lower ping."
                ),
            ),
        )
    } else if delta_ms < 120.0 {
        (
            "warn",
            "D",
            tr_en("Yüksek Bufferbloat", "High Bufferbloat").to_string(),
            tr_en_string(
                format!(
                    "Yük altında +{delta_ms} ms ciddi ping artışı algılandı. Modem/router QoS (SQM) etkinleştirmeniz önerilir."
                ),
                format!(
                    "Significant +{delta_ms} ms latency spike under load. Enabling router QoS / SQM is recommended."
                ),
            ),
        )
    } else {
        (
            "bad",
            "F",
            tr_en("Kritik Bufferbloat", "Severe Bufferbloat").to_string(),
            tr_en_string(
                format!(
                    "Yük altında +{delta_ms} ms çok yüksek kuyruk gecikmesi oluşuyor. Modem QoS ayarı ve kablolu bağlantı önerilir."
                ),
                format!(
                    "Severe +{delta_ms} ms queue buildup under load. Router QoS / SQM and wired Ethernet are strongly advised."
                ),
            ),
        )
    }
}

fn scan_ping_target(target: PingTargetDef, probes: usize) -> Value {
    let parsed_ip = target.ip.parse::<Ipv4Addr>().ok();
    let mut samples: Vec<Option<f64>> = Vec::with_capacity(probes);
    for i in 0..probes {
        let res = parsed_ip.and_then(|ip| icmp_ping_once(ip, 1000));
        samples.push(res);
        if i + 1 < probes {
            thread::sleep(Duration::from_millis(40));
        }
    }
    let stats = compute_ping_stats(&samples);
    let ok = stats.received > 0;
    let (grade, grade_label, summary) =
        classify_ping_grade(ok, stats.avg_ms, stats.jitter_ms, stats.loss_pct);
    let samples_json: Vec<Value> = samples
        .into_iter()
        .map(|s| match s {
            Some(v) => json!(v),
            None => Value::Null,
        })
        .collect();

    json!({
        "provider_id": target.provider_id,
        "target_name": target.name,
        "target_ip": target.ip,
        "region": tr_en(target.region_tr, target.region_en),
        "ok": ok,
        "sent": stats.sent,
        "received": stats.received,
        "lost": stats.lost,
        "packet_loss_pct": stats.loss_pct,
        "avg_ms": stats.avg_ms,
        "min_ms": stats.min_ms,
        "max_ms": stats.max_ms,
        "jitter_ms": stats.jitter_ms,
        "samples_ms": samples_json,
        "grade": grade,
        "grade_label": grade_label,
        "summary": summary,
        "tested_at": Local::now().format("%H:%M:%S").to_string(),
        "rank": 99,
        "badge": "",
    })
}

fn measure_curl_download_bps(url: &str, max_time_sec: &str) -> Option<f64> {
    let mut cmd = hidden_command("curl.exe");
    cmd.args([
        "-s",
        "-L",
        "-o",
        if cfg!(windows) { "NUL" } else { "/dev/null" },
        "--connect-timeout",
        "2",
        "--max-time",
        max_time_sec,
        "-w",
        "%{speed_download}",
        url,
    ]);
    let out = cmd.output().ok()?;
    let txt = String::from_utf8_lossy(&out.stdout)
        .trim()
        .replace(',', ".");
    let bps = txt.parse::<f64>().ok()?;
    if bps > 1000.0 { Some(bps) } else { None }
}

fn measure_curl_upload_bps(url: &str, max_time_sec: &str) -> Option<f64> {
    let mut cmd = hidden_command("curl.exe");
    cmd.stdin(Stdio::piped()).args([
        "-s",
        "-o",
        if cfg!(windows) { "NUL" } else { "/dev/null" },
        "--connect-timeout",
        "2",
        "--max-time",
        max_time_sec,
        "-X",
        "POST",
        "--data-binary",
        "@-",
        "-w",
        "%{speed_upload}",
        url,
    ]);
    let mut child = cmd.spawn().ok()?;
    if let Some(mut stdin) = child.stdin.take() {
        let chunk = vec![0x41u8; 64 * 1024];
        for _ in 0..32 {
            if stdin.write_all(&chunk).is_err() {
                break;
            }
        }
    }
    let out = child.wait_with_output().ok()?;
    let txt = String::from_utf8_lossy(&out.stdout)
        .trim()
        .replace(',', ".");
    let bps = txt.parse::<f64>().ok()?;
    if bps > 1000.0 { Some(bps) } else { None }
}

fn run_bufferbloat_probe(target_ip: &str, idle_avg_ms: f64) -> Value {
    let Ok(ip) = target_ip.parse::<Ipv4Addr>() else {
        return json!({
            "ok": false,
            "idle_avg_ms": idle_avg_ms,
            "loaded_avg_ms": Value::Null,
            "delta_ms": Value::Null,
            "download_mbps": Value::Null,
            "upload_mbps": Value::Null,
            "grade": "warn",
            "grade_letter": "—",
            "classification": tr_en("Ölçülemedi", "Unavailable"),
            "description": tr_en("Geçerli hedef IP bulunamadı.", "No valid target IP available."),
        });
    };

    let dl1 = thread::spawn(|| {
        measure_curl_download_bps("https://speed.cloudflare.com/__down?bytes=20000000", "2.6")
    });
    let dl2 = thread::spawn(|| {
        measure_curl_download_bps("https://speed.cloudflare.com/__down?bytes=20000000", "2.6")
    });
    let ul1 = thread::spawn(|| measure_curl_upload_bps("https://speed.cloudflare.com/__up", "2.4"));

    // Allow TCP streams to ramp up before measuring loaded RTT
    thread::sleep(Duration::from_millis(280));
    let mut loaded_samples = Vec::with_capacity(10);
    for i in 0..10 {
        if let Some(ms) = icmp_ping_once(ip, 1000) {
            loaded_samples.push(ms);
        }
        if i + 1 < 10 {
            thread::sleep(Duration::from_millis(180));
        }
    }

    let dl_bps_total =
        dl1.join().ok().flatten().unwrap_or(0.0) + dl2.join().ok().flatten().unwrap_or(0.0);
    let ul_bps_total = ul1.join().ok().flatten().unwrap_or(0.0);

    let download_mbps = if dl_bps_total > 1000.0 {
        Some(round1((dl_bps_total * 8.0) / 1_000_000.0))
    } else {
        None
    };
    let upload_mbps = if ul_bps_total > 1000.0 {
        Some(round1((ul_bps_total * 8.0) / 1_000_000.0))
    } else {
        None
    };

    if loaded_samples.is_empty() {
        return json!({
            "ok": false,
            "idle_avg_ms": round1(idle_avg_ms),
            "loaded_avg_ms": Value::Null,
            "delta_ms": Value::Null,
            "download_mbps": download_mbps,
            "upload_mbps": upload_mbps,
            "grade": "warn",
            "grade_letter": "—",
            "classification": tr_en("Ölçülemedi", "Unavailable"),
            "description": tr_en(
                "Yük testi sırasında ICMP yanıtı alınamadı.",
                "No ICMP responses were received during the load test."
            ),
        });
    }

    let loaded_avg = round1(loaded_samples.iter().sum::<f64>() / loaded_samples.len() as f64);
    let delta_ms = round1((loaded_avg - idle_avg_ms).max(0.0));
    let (grade, letter, classification, description) = classify_bufferbloat(delta_ms);

    json!({
        "ok": true,
        "idle_avg_ms": round1(idle_avg_ms),
        "loaded_avg_ms": loaded_avg,
        "delta_ms": delta_ms,
        "download_mbps": download_mbps,
        "upload_mbps": upload_mbps,
        "grade": grade,
        "grade_letter": letter,
        "classification": classification,
        "description": description,
    })
}

pub fn run_connection_quality_test(scan_all: bool, run_bufferbloat: bool) -> Value {
    let targets: &[PingTargetDef] = if scan_all {
        PING_TARGETS
    } else {
        &PING_TARGETS[..1]
    };

    let handles: Vec<_> = targets
        .iter()
        .copied()
        .map(|t| thread::spawn(move || scan_ping_target(t, 12)))
        .collect();

    let mut ranked: Vec<Value> = handles.into_iter().filter_map(|h| h.join().ok()).collect();
    ranked.sort_by(|a, b| {
        let ok_a = if a["ok"].as_bool().unwrap_or(false) {
            0
        } else {
            1
        };
        let ok_b = if b["ok"].as_bool().unwrap_or(false) {
            0
        } else {
            1
        };
        let loss_a = a["packet_loss_pct"].as_f64().unwrap_or(100.0);
        let loss_b = b["packet_loss_pct"].as_f64().unwrap_or(100.0);
        let avg_a = a["avg_ms"].as_f64().unwrap_or(9999.0);
        let avg_b = b["avg_ms"].as_f64().unwrap_or(9999.0);
        let jit_a = a["jitter_ms"].as_f64().unwrap_or(9999.0);
        let jit_b = b["jitter_ms"].as_f64().unwrap_or(9999.0);
        (ok_a, loss_a.to_bits(), avg_a.to_bits(), jit_a.to_bits()).cmp(&(
            ok_b,
            loss_b.to_bits(),
            avg_b.to_bits(),
            jit_b.to_bits(),
        ))
    });

    for (idx, row) in ranked.iter_mut().enumerate() {
        let rank = idx + 1;
        row["rank"] = json!(rank);
        let ok = row["ok"].as_bool().unwrap_or(false);
        let badge = if !ok {
            tr_en("Erişilemedi", "Unreachable").to_string()
        } else if rank == 1 {
            tr_en("En Hızlı #1", "Fastest #1").to_string()
        } else if rank == 2 {
            tr_en("2. En Hızlı", "#2 Fastest").to_string()
        } else {
            format!("#{rank}")
        };
        row["badge"] = json!(badge);
    }

    let fastest = ranked
        .iter()
        .find(|r| r["ok"].as_bool().unwrap_or(false))
        .cloned();
    let fastest_ip = fastest
        .as_ref()
        .and_then(|f| f["target_ip"].as_str())
        .unwrap_or("")
        .to_string();
    let runner_up = ranked
        .iter()
        .find(|r| {
            r["ok"].as_bool().unwrap_or(false)
                && r["target_ip"].as_str() != Some(fastest_ip.as_str())
        })
        .cloned();

    let bufferbloat = if run_bufferbloat {
        if let Some(ref f) = fastest {
            let idle = f["avg_ms"].as_f64().unwrap_or(25.0);
            let ip = f["target_ip"].as_str().unwrap_or("1.1.1.1");
            run_bufferbloat_probe(ip, idle)
        } else {
            json!({
                "ok": false,
                "idle_avg_ms": Value::Null,
                "loaded_avg_ms": Value::Null,
                "delta_ms": Value::Null,
                "download_mbps": Value::Null,
                "upload_mbps": Value::Null,
                "grade": "bad",
                "grade_letter": "—",
                "classification": tr_en("Bağlantı Yok", "Offline"),
                "description": tr_en(
                    "Hiçbir sunucuya ulaşılamadığı için bufferbloat ölçülemedi.",
                    "Bufferbloat could not be measured because no server responded."
                ),
            })
        }
    } else {
        Value::Null
    };

    let ping = fastest.clone().or_else(|| ranked.first().cloned());
    let network_latency = get_network_latency_status();

    json!({
        "ok": fastest.is_some(),
        "targets_ranked": ranked,
        "fastest": fastest,
        "runner_up": runner_up,
        "ping": ping,
        "bufferbloat": bufferbloat,
        "network_latency": network_latency,
        "tested_at": Local::now().format("%H:%M:%S").to_string(),
    })
}

fn sanitize_interface_guid(guid: &str) -> String {
    let trimmed = guid.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let clean: String = trimmed
        .chars()
        .filter(|c| c.is_ascii_hexdigit() || *c == '-' || *c == '{' || *c == '}')
        .collect();
    if clean.starts_with('{') && clean.ends_with('}') && clean.len() == 38 {
        clean
    } else {
        String::new()
    }
}

fn iface_subkey(guid: &str) -> String {
    format!(r"{TCPIP_INTERFACES_PREFIX}\{guid}")
}

fn get_active_latency_snapshot_summary() -> Option<Value> {
    for snap in list_backup_snapshots() {
        if snap.capsule_id == "network_latency"
            && !snap.reverted
            && let Some(Value::Object(nl_b)) = snap.before_state.get("network_latency_backup")
        {
            let count = nl_b
                .get("entries")
                .and_then(Value::as_array)
                .map(Vec::len)
                .unwrap_or(4);
            return Some(json!({
                "snapshot_id": snap.snapshot_id,
                "created_at": snap.created_at,
                "label": snap.label,
                "adapter_name": nl_b.get("adapter_name").and_then(Value::as_str).unwrap_or(""),
                "entries_count": count,
            }));
        }
    }
    None
}

pub fn get_network_latency_status() -> Value {
    let net = get_active_network_dns();
    let guid = sanitize_interface_guid(&net.interface_guid);
    let iface_key = if !guid.is_empty() {
        Some(iface_subkey(&guid))
    } else {
        None
    };

    let cur_ack = iface_key
        .as_deref()
        .and_then(|k| read_hklm_dword(k, "TcpAckFrequency", None));
    let cur_nodelay = iface_key
        .as_deref()
        .and_then(|k| read_hklm_dword(k, "TCPNoDelay", None));
    let cur_throttle = read_hklm_dword(MMCSS_SUBKEY, "NetworkThrottlingIndex", None);
    let cur_resp = read_hklm_dword(MMCSS_SUBKEY, "SystemResponsiveness", None);

    let ack_opt = cur_ack == Some(1);
    let nodelay_opt = cur_nodelay == Some(1);
    let throttle_opt = cur_throttle == Some(0xFFFF_FFFF);
    let resp_opt = cur_resp == Some(0);

    let fmt_opt_num = |val: Option<i64>, default_hint_tr: &str, default_hint_en: &str| -> String {
        match val {
            Some(v) => {
                if v == 0xFFFF_FFFF {
                    "0xFFFFFFFF".to_string()
                } else {
                    v.to_string()
                }
            }
            None => tr_en_string(
                format!("tanımlı değil (varsayılan: {default_hint_tr})"),
                format!("not set (default: {default_hint_en})"),
            ),
        }
    };

    let params = vec![
        json!({
            "label": tr_en("TCP ACK Sıklığı (Anında Onay)", "TCP ACK Frequency (Immediate ACK)"),
            "name": "TcpAckFrequency",
            "current_display": fmt_opt_num(cur_ack, "2", "2"),
            "target_display": "1",
            "optimized": ack_opt,
        }),
        json!({
            "label": tr_en("Nagle Algoritması Devre Dışı", "Disable Nagle Algorithm"),
            "name": "TCPNoDelay",
            "current_display": fmt_opt_num(cur_nodelay, "0", "0"),
            "target_display": "1",
            "optimized": nodelay_opt,
        }),
        json!({
            "label": tr_en("Ağ Darboğaz Kısıtlaması (MMCSS)", "Network Throttling Index (MMCSS)"),
            "name": "NetworkThrottlingIndex",
            "current_display": fmt_opt_num(cur_throttle, "10", "10"),
            "target_display": "0xFFFFFFFF",
            "optimized": throttle_opt,
        }),
        json!({
            "label": tr_en("Sistem Tepki Önceliği", "System Responsiveness (MMCSS)"),
            "name": "SystemResponsiveness",
            "current_display": fmt_opt_num(cur_resp, "20", "20"),
            "target_display": "0",
            "optimized": resp_opt,
        }),
    ];

    let is_optimized = ack_opt && nodelay_opt && throttle_opt && resp_opt;
    let active_snapshot = get_active_latency_snapshot_summary();

    json!({
        "ok": net.ok && !guid.is_empty(),
        "adapter_name": net.adapter_name,
        "interface_guid": guid,
        "is_optimized": is_optimized,
        "active_snapshot": active_snapshot.unwrap_or(Value::Null),
        "params": params,
    })
}

#[derive(Debug, Clone)]
pub struct RegistryDwordOp {
    pub subkey: String,
    pub name: String,
    pub value: Option<u32>, // Some(v) => set DWORD, None => delete value
}

#[cfg(windows)]
fn apply_hklm_ops_direct(ops: &[RegistryDwordOp]) -> Result<(), String> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_SET_VALUE};

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    for op in ops {
        let (key, _) = hklm
            .create_subkey_with_flags(&op.subkey, KEY_SET_VALUE)
            .map_err(|e| format!("HKLM\\{}: {e}", op.subkey))?;
        match op.value {
            Some(v) => key
                .set_value(&op.name, &v)
                .map_err(|e| format!("HKLM\\{}\\{}: {e}", op.subkey, op.name))?,
            None => {
                if let Err(e) = key.delete_value(&op.name)
                    && e.kind() != std::io::ErrorKind::NotFound
                {
                    return Err(format!("HKLM\\{}\\{}: {e}", op.subkey, op.name));
                }
            }
        }
    }
    Ok(())
}

#[cfg(not(windows))]
fn apply_hklm_ops_direct(_ops: &[RegistryDwordOp]) -> Result<(), String> {
    Err("Windows only".to_string())
}

fn verify_hklm_ops(ops: &[RegistryDwordOp]) -> bool {
    for op in ops {
        let cur = read_hklm_dword(&op.subkey, &op.name, None).map(|v| v as u32);
        if cur != op.value {
            return false;
        }
    }
    true
}

pub fn apply_hklm_registry_ops(ops: &[RegistryDwordOp]) -> (bool, String) {
    if !cfg!(windows) {
        return (
            false,
            tr_en(
                "TCP/IP kayıt defteri ayarı yalnızca Windows'ta desteklenir.",
                "TCP/IP registry tweaks are only supported on Windows.",
            )
            .to_string(),
        );
    }

    if is_windows_admin() && apply_hklm_ops_direct(ops).is_ok() {
        return (true, String::new());
    }

    if apply_hklm_ops_direct(ops).is_ok() {
        return (true, String::new());
    }

    // Elevate via hidden PowerShell script
    let mut ps_lines = Vec::new();
    for op in ops {
        let safe_sub = op.subkey.replace('\'', "''");
        let safe_name = op.name.replace('\'', "''");
        let reg_path = format!("Registry::HKEY_LOCAL_MACHINE\\{safe_sub}");
        match op.value {
            Some(v) => {
                ps_lines.push(format!(
                    "if (-not (Test-Path '{reg_path}')) {{ New-Item -Path '{reg_path}' -Force | Out-Null }}; \
                     New-ItemProperty -Path '{reg_path}' -Name '{safe_name}' -PropertyType DWord -Value ([uint32]{v}) -Force | Out-Null"
                ));
            }
            None => {
                ps_lines.push(format!(
                    "Remove-ItemProperty -Path '{reg_path}' -Name '{safe_name}' -ErrorAction SilentlyContinue"
                ));
            }
        }
    }
    let ps_cmd = ps_lines.join("; ");
    let params = format!("-NoProfile -WindowStyle Hidden -Command \"{ps_cmd}\"");
    if !shell_execute_elevated("powershell.exe", &params, 0) {
        return (
            false,
            tr_en(
                "TCP/IP değişikliği için yönetici (UAC) onayı iptal edildi.",
                "Administrator (UAC) approval was cancelled for TCP/IP change.",
            )
            .to_string(),
        );
    }

    for _ in 0..12 {
        thread::sleep(Duration::from_millis(320));
        if verify_hklm_ops(ops) {
            return (true, String::new());
        }
    }

    (
        false,
        tr_en(
            "TCP/IP kayıt defteri değişikliği doğrulanamadı — yönetici onayı reddedilmiş olabilir.",
            "Could not verify TCP/IP registry update — UAC prompt may have been declined.",
        )
        .to_string(),
    )
}

pub fn apply_network_latency_mode() -> (bool, String, Value) {
    let net = get_active_network_dns();
    let guid = sanitize_interface_guid(&net.interface_guid);
    if !net.ok || guid.is_empty() {
        return (
            false,
            tr_en(
                "Aktif ağ bağdaştırıcısı GUID değeri okunamadı.",
                "Could not read active network adapter GUID.",
            )
            .to_string(),
            get_network_latency_status(),
        );
    }

    let iface_key = iface_subkey(&guid);
    let before_entries = vec![
        (iface_key.as_str(), "TcpAckFrequency"),
        (iface_key.as_str(), "TCPNoDelay"),
        (MMCSS_SUBKEY, "NetworkThrottlingIndex"),
        (MMCSS_SUBKEY, "SystemResponsiveness"),
    ];

    let mut entries_json = Vec::new();
    for (subkey, name) in &before_entries {
        let cur = read_hklm_dword(subkey, name, None);
        entries_json.push(json!({
            "subkey": subkey,
            "name": name,
            "existed": cur.is_some(),
            "value": cur.map(|v| v as u32),
        }));
    }

    let ops = vec![
        RegistryDwordOp {
            subkey: iface_key.clone(),
            name: "TcpAckFrequency".to_string(),
            value: Some(1),
        },
        RegistryDwordOp {
            subkey: iface_key,
            name: "TCPNoDelay".to_string(),
            value: Some(1),
        },
        RegistryDwordOp {
            subkey: MMCSS_SUBKEY.to_string(),
            name: "NetworkThrottlingIndex".to_string(),
            value: Some(0xFFFF_FFFF),
        },
        RegistryDwordOp {
            subkey: MMCSS_SUBKEY.to_string(),
            name: "SystemResponsiveness".to_string(),
            value: Some(0),
        },
    ];

    let (ok, err) = apply_hklm_registry_ops(&ops);
    if !ok {
        return (false, err, get_network_latency_status());
    }

    let mut before_state = Map::new();
    before_state.insert(
        "network_latency_backup".into(),
        json!({
            "adapter_name": net.adapter_name,
            "interface_guid": guid,
            "entries": entries_json,
        }),
    );

    let changes = vec![
        format!("TcpAckFrequency → 1 ({})", net.adapter_name),
        format!("TCPNoDelay → 1 ({})", net.adapter_name),
        "NetworkThrottlingIndex → 0xFFFFFFFF".to_string(),
        "SystemResponsiveness → 0".to_string(),
    ];

    let _ = create_backup_snapshot(
        &tr_en_string(
            format!("⚡ TCP/IP Düşük Gecikme Modu ({})", net.adapter_name),
            format!("⚡ TCP/IP Low-Latency Mode ({})", net.adapter_name),
        ),
        "network_latency",
        Some(before_state),
        changes,
    );

    (
        true,
        tr_en_string(
            format!(
                "TCP/IP Düşük Gecikme Modu '{}' için uygulandı (4 kayıt anahtarı optimize edildi ve Snapshot yedeği alındı).",
                net.adapter_name
            ),
            format!(
                "TCP/IP Low-Latency Mode applied for '{}' (4 registry keys optimized with automatic BackupSnapshot).",
                net.adapter_name
            ),
        ),
        get_network_latency_status(),
    )
}

pub fn restore_network_latency_backup_object(nl_b: &Map<String, Value>) -> (bool, String) {
    let entries = nl_b
        .get("entries")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if entries.is_empty() {
        return (
            false,
            tr_en(
                "Ağ yedeğinde geri yüklenecek anahtar bulunamadı.",
                "No registry keys found in network snapshot.",
            )
            .to_string(),
        );
    }

    let mut ops = Vec::new();
    for entry in entries {
        let Some(subkey) = entry.get("subkey").and_then(Value::as_str) else {
            continue;
        };
        let Some(name) = entry.get("name").and_then(Value::as_str) else {
            continue;
        };
        let existed = entry
            .get("existed")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let value = if existed {
            entry.get("value").and_then(Value::as_u64).map(|v| v as u32)
        } else {
            None
        };
        ops.push(RegistryDwordOp {
            subkey: subkey.to_string(),
            name: name.to_string(),
            value,
        });
    }

    if ops.is_empty() {
        return (
            false,
            tr_en(
                "Geçerli ağ kayıt anahtarı bulunamadı.",
                "No valid network registry entries found.",
            )
            .to_string(),
        );
    }

    apply_hklm_registry_ops(&ops)
}

pub fn revert_network_latency_mode(snapshot_id: &str, to_defaults: bool) -> (bool, String, Value) {
    let snaps = list_backup_snapshots();
    let target_snap = if !to_defaults {
        if !snapshot_id.trim().is_empty() {
            snaps.into_iter().find(|s| {
                s.snapshot_id == snapshot_id.trim()
                    && s.before_state.contains_key("network_latency_backup")
            })
        } else {
            snaps.into_iter().find(|s| {
                s.capsule_id == "network_latency"
                    && !s.reverted
                    && s.before_state.contains_key("network_latency_backup")
            })
        }
    } else {
        None
    };

    if let Some(snap) = target_snap
        && let Some(Value::Object(nl_b)) = snap.before_state.get("network_latency_backup")
    {
        let (ok, err) = restore_network_latency_backup_object(nl_b);
        if ok {
            mark_snapshot_reverted(&snap.snapshot_id);
            return (
                true,
                tr_en(
                    "Önceki TCP/IP ağ kayıt defteri yedeği eksiksiz geri yüklendi.",
                    "Previous TCP/IP network registry snapshot restored cleanly.",
                )
                .to_string(),
                get_network_latency_status(),
            );
        }
        return (false, err, get_network_latency_status());
    }

    // Fallback: restore Windows default values for active adapter + MMCSS
    let net = get_active_network_dns();
    let guid = sanitize_interface_guid(&net.interface_guid);
    let mut ops = vec![
        RegistryDwordOp {
            subkey: MMCSS_SUBKEY.to_string(),
            name: "NetworkThrottlingIndex".to_string(),
            value: Some(10),
        },
        RegistryDwordOp {
            subkey: MMCSS_SUBKEY.to_string(),
            name: "SystemResponsiveness".to_string(),
            value: Some(20),
        },
    ];
    if !guid.is_empty() {
        let iface_key = iface_subkey(&guid);
        ops.push(RegistryDwordOp {
            subkey: iface_key.clone(),
            name: "TcpAckFrequency".to_string(),
            value: None,
        });
        ops.push(RegistryDwordOp {
            subkey: iface_key,
            name: "TCPNoDelay".to_string(),
            value: None,
        });
    }

    let (ok, err) = apply_hklm_registry_ops(&ops);
    if !ok {
        return (false, err, get_network_latency_status());
    }

    // Mark any active network_latency snapshots reverted so UI stays consistent
    for snap in list_backup_snapshots() {
        if snap.capsule_id == "network_latency" && !snap.reverted {
            mark_snapshot_reverted(&snap.snapshot_id);
        }
    }

    (
        true,
        tr_en(
            "Windows varsayılan TCP/IP ağ ayarlarına dönüldü.",
            "Restored Windows default TCP/IP network settings.",
        )
        .to_string(),
        get_network_latency_status(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ping_stats_math() {
        let samples = vec![Some(20.0), Some(22.0), None, Some(21.0), Some(25.0)];
        let stats = compute_ping_stats(&samples);
        assert_eq!(stats.sent, 5);
        assert_eq!(stats.received, 4);
        assert_eq!(stats.lost, 1);
        assert_eq!(stats.loss_pct, 20.0);
        assert_eq!(stats.avg_ms, Some(22.0));
        assert_eq!(stats.min_ms, Some(20.0));
        assert_eq!(stats.max_ms, Some(25.0));
        // Consecutive diffs: |22-20|=2, |21-22|=1, |25-21|=4 => avg 7/3 = 2.3
        assert_eq!(stats.jitter_ms, Some(2.3));
    }

    #[test]
    fn bufferbloat_grading() {
        assert_eq!(classify_bufferbloat(2.1).1, "A+");
        assert_eq!(classify_bufferbloat(9.4).1, "A");
        assert_eq!(classify_bufferbloat(22.0).1, "B");
        assert_eq!(classify_bufferbloat(45.0).1, "C");
        assert_eq!(classify_bufferbloat(90.0).1, "D");
        assert_eq!(classify_bufferbloat(150.0).1, "F");
    }

    #[test]
    fn guid_sanitization() {
        assert_eq!(
            sanitize_interface_guid("{3D8CC736-ADD3-4DE1-A227-F598C76FA5C8}"),
            "{3D8CC736-ADD3-4DE1-A227-F598C76FA5C8}"
        );
        assert_eq!(sanitize_interface_guid("bad-guid; rm -rf /"), "");
    }
}
