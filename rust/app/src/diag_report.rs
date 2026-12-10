use std::fs;
use std::path::PathBuf;
use std::thread;

use chrono::Local;
use regex::Regex;
use serde::Serialize;

use crate::app_lifecycle::APP_VERSION;
use crate::i18n::{tr_en, tr_en_string};
use crate::scanner::{SystemSpecs, get_available_drives, get_system_specs, read_live_cpu_ram};
use crate::sensors::read_thermal_snapshot;
use crate::settings_store::home_dir;
use crate::startup_manager::scan_startup_manager;
use crate::storage_radar::read_physical_disks_health;
use crate::stutter_audit::run_stutter_audit;
use crate::win_helpers::{get_active_power_scheme, is_windows_admin};

#[derive(Debug, Clone, Serialize)]
pub struct DiagnosticReport {
    pub ok: bool,
    pub generated_at: String,
    pub filename: String,
    pub markdown: String,
    pub line_count: usize,
    pub char_count: usize,
    pub redacted_items: Vec<String>,
}

pub fn redact_personal_data(input: &str, username: &str, computer_name: &str) -> String {
    let mut out = input.to_string();

    if let Ok(re_users) = Regex::new(r#"(?i)([A-Za-z]:\\Users\\)([^\\/:*?"<>|\r\n]+)"#) {
        out = re_users.replace_all(&out, "${1}[USER]").into_owned();
    }
    if let Ok(re_users_fwd) = Regex::new(r#"(?i)([A-Za-z]:/Users/)([^/:*?"<>|\r\n]+)"#) {
        out = re_users_fwd.replace_all(&out, "${1}[USER]").into_owned();
    }
    if let Ok(re_sid) = Regex::new(r"S-1-5-21-[0-9-]+") {
        out = re_sid.replace_all(&out, "[SID]").into_owned();
    }
    if let Ok(re_email) = Regex::new(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}") {
        out = re_email.replace_all(&out, "[EMAIL]").into_owned();
    }
    if let Ok(re_ip) = Regex::new(
        r"\b(?:192\.168\.\d{1,3}\.\d{1,3}|10\.\d{1,3}\.\d{1,3}\.\d{1,3}|172\.(?:1[6-9]|2\d|3[01])\.\d{1,3}\.\d{1,3})\b",
    ) {
        out = re_ip.replace_all(&out, "[LAN-IP]").into_owned();
    }

    let u = username.trim();
    if u.len() >= 3 {
        let pat = format!(r"(?i)\b{}\b", regex::escape(u));
        if let Ok(re_u) = Regex::new(&pat) {
            out = re_u.replace_all(&out, "[USER]").into_owned();
        }
    }

    let c = computer_name.trim();
    if c.len() >= 3 {
        let pat = format!(r"(?i)\b{}\b", regex::escape(c));
        if let Ok(re_c) = Regex::new(&pat) {
            out = re_c.replace_all(&out, "[PC]").into_owned();
        }
    }

    out
}

pub fn generate_diagnostic_report(
    cached_specs: Option<SystemSpecs>,
    active_capsule: &str,
) -> DiagnosticReport {
    let now = Local::now();
    let generated_at = now.format("%Y-%m-%d %H:%M:%S").to_string();
    let filename = format!("CoreOptimizer-Report-{}.md", now.format("%Y%m%d-%H%M%S"));
    let admin = is_windows_admin();

    let specs_h = thread::spawn(move || cached_specs.unwrap_or_else(get_system_specs));
    let stutter_h = thread::spawn(|| run_stutter_audit(168));
    let disks_h = thread::spawn(move || read_physical_disks_health(admin));
    let startup_h = thread::spawn(scan_startup_manager);
    let thermal_h = thread::spawn(|| read_thermal_snapshot(true));

    let specs = specs_h.join().unwrap_or_else(|_| get_system_specs());
    let stutter = stutter_h.join().ok();
    let phys_disks = disks_h.join().unwrap_or_default();
    let startup = startup_h.join().ok();
    let thermal = thermal_h.join().ok();
    let drives = get_available_drives();
    let (cpu_pct, _cores_phys, _cores_log, ram_used_gb, ram_total_gb, ram_pct) =
        read_live_cpu_ram();
    let (_guid, power_name) = get_active_power_scheme("", None);

    let mut md = String::with_capacity(2400);
    md.push_str(&format!(
        "# {}\n",
        tr_en(
            "Core Optimizer — Sistem & Hata Teşhis Raporu",
            "Core Optimizer — System & Diagnostics Report"
        )
    ));
    md.push_str(&format!(
        "- **{}:** {} | **{}:** v{} | **{}:** {}\n\n",
        tr_en("Tarih", "Generated"),
        generated_at,
        tr_en("Sürüm", "Version"),
        APP_VERSION,
        tr_en("Gizlilik", "Privacy"),
        tr_en(
            "Kullanıcı adı, PC adı, LAN IP, e-posta ve SID maskelendi",
            "Username, hostname, LAN IP, email & SID redacted"
        )
    ));

    // 1. Hardware & OS
    md.push_str(&format!(
        "## 1. {}\n",
        tr_en("Donanım & İşletim Sistemi", "Hardware & OS")
    ));
    md.push_str(&format!("- **CPU:** {}\n", specs.cpu_name));
    md.push_str(&format!("- **GPU:** {}\n", specs.gpu_name));
    md.push_str(&format!("- **RAM:** {}\n", specs.ram_total));
    md.push_str(&format!(
        "- **{}:** {} (BIOS: {})\n",
        tr_en("Anakart", "Motherboard"),
        specs.motherboard,
        specs.bios_version
    ));
    md.push_str(&format!(
        "- **OS:** {} ({})\n",
        specs.os_version, specs.directx_version
    ));
    md.push_str(&format!(
        "- **{}:** {} | **{}:** {}\n\n",
        tr_en("Güç Planı", "Power Plan"),
        if power_name.is_empty() {
            "—"
        } else {
            &power_name
        },
        tr_en("Aktif Kapsül", "Active Capsule"),
        if active_capsule.is_empty() {
            tr_en("Yok", "None")
        } else {
            active_capsule
        }
    ));

    // 2. Live Telemetry
    md.push_str(&format!(
        "## 2. {}\n",
        tr_en(
            "Anlık Kaynak & Termal Durum",
            "Live Resource & Thermal Snapshot"
        )
    ));
    md.push_str(&format!(
        "- **CPU:** {:.1}% | **RAM:** {:.1}% ({:.1} / {:.1} GB)\n",
        cpu_pct, ram_pct, ram_used_gb, ram_total_gb
    ));
    if let Some(th) = thermal {
        let gpu_t = th
            .gpu_temp_c
            .map(|v| format!("{v:.0} °C"))
            .unwrap_or_else(|| "—".into());
        let gpu_w = th
            .gpu_power_w
            .map(|v| format!("{v:.0} W"))
            .unwrap_or_else(|| "—".into());
        let gpu_fan = th
            .gpu_fan_pct
            .map(|v| format!("{v}%"))
            .unwrap_or_else(|| "Auto".into());
        md.push_str(&format!(
            "- **GPU {}:** {} | **{}:** {} | **Fan:** {}\n\n",
            tr_en("Sıcaklık", "Temp"),
            gpu_t,
            tr_en("Güç", "Power"),
            gpu_w,
            gpu_fan
        ));
    } else {
        md.push('\n');
    }

    // 3. Storage & SSD SMART
    md.push_str(&format!(
        "## 3. {}\n",
        tr_en(
            "Disk & SSD S.M.A.R.T. Sağlığı",
            "Storage & SSD S.M.A.R.T. Health"
        )
    ));
    for d in &phys_disks {
        let temp_txt = d
            .temperature_c
            .map(|t| format!("{t} °C"))
            .unwrap_or_else(|| "—".into());
        let wear_txt = d
            .remaining_life_pct
            .map(|r| format!("{}% {}", r, tr_en("kalan ömür", "life left")))
            .unwrap_or_else(|| "—".into());
        md.push_str(&format!(
            "- **{}** [{} / {}] — {} • {} • {} • {}\n",
            d.name, d.bus_type, d.media_type, d.size_human, d.health_status, temp_txt, wear_txt
        ));
    }
    for drv in &drives {
        md.push_str(&format!(
            "- **{}** {:.1} GB {} / {:.1} GB ({:.0}% {})\n",
            drv.mountpoint,
            drv.free_gb,
            tr_en("boş", "free"),
            drv.total_gb,
            drv.used_pct,
            tr_en("dolu", "used")
        ));
    }
    md.push('\n');

    // 4. Startup & Background Summary
    if let Some(st) = startup {
        md.push_str(&format!(
            "## 4. {}\n",
            tr_en(
                "Başlangıç Uygulamaları & Zamanlanmış Görevler",
                "Startup Apps & Scheduled Tasks"
            )
        ));
        md.push_str(&format!(
            "- **{}:** {} {} / {} {} | **{}:** {}\n",
            tr_en("Toplam", "Total"),
            st.enabled_count,
            tr_en("etkin", "enabled"),
            st.disabled_count,
            tr_en("devre dışı", "disabled"),
            tr_en("Yüksek Etki", "High Impact"),
            st.high_impact_count
        ));
        let high_names: Vec<String> = st
            .items
            .iter()
            .filter(|i| i.enabled && !i.protected && i.impact == "high")
            .take(8)
            .map(|i| format!("{} ({})", i.name, i.source_label))
            .collect();
        if !high_names.is_empty() {
            md.push_str(&format!(
                "- **{}:** {}\n",
                tr_en("Yüksek etkili etkin öğeler", "Enabled high-impact items"),
                high_names.join(", ")
            ));
        }
        md.push('\n');
    }

    // 5. Windows Error Center (Last 7 Days)
    if let Some(rep) = stutter {
        md.push_str(&format!(
            "## 5. {}\n",
            tr_en(
                "Windows Hata Merkezi (Son 7 Gün)",
                "Windows Error Center (Last 7 Days)"
            )
        ));
        md.push_str(&format!(
            "- **{}:** {}/100 | **{}:** {} | **{}:** {} | **{}:** {}\n",
            tr_en("Kararlılık Skoru", "Stability Score"),
            rep.stability_score,
            tr_en("Kritik", "Critical"),
            rep.critical_count,
            tr_en("Uyarı", "Warnings"),
            rep.warning_count,
            tr_en("Durum", "Verdict"),
            rep.verdict_title
        ));
        if rep.incidents.is_empty() {
            md.push_str(&format!(
                "- {}\n\n",
                tr_en(
                    "Son 7 günde kritik sistem veya sürücü hatası tespit edilmedi.",
                    "No critical system or driver errors detected in the last 7 days."
                )
            ));
        } else {
            for inc in rep.incidents.iter().take(8) {
                md.push_str(&format!(
                    "- **[{} • Event {} ×{}]** {} — {}\n",
                    inc.severity.to_uppercase(),
                    inc.event_id,
                    inc.count,
                    inc.title,
                    inc.plain_cause
                ));
            }
            md.push('\n');
        }
    }

    md.push_str(&format!(
        "---\n_{}_\n",
        tr_en_string(
            format!("Core Optimizer v{APP_VERSION} ile oluşturuldu • Kişisel veriler otomatik maskelenmiştir."),
            format!("Generated by Core Optimizer v{APP_VERSION} • Personal identifiers automatically redacted.")
        )
    ));

    let username = std::env::var("USERNAME").unwrap_or_default();
    let computer = std::env::var("COMPUTERNAME").unwrap_or_default();
    let redacted_md = redact_personal_data(&md, &username, &computer);
    let line_count = redacted_md.lines().count();
    let char_count = redacted_md.chars().count();

    DiagnosticReport {
        ok: true,
        generated_at,
        filename,
        markdown: redacted_md,
        line_count,
        char_count,
        redacted_items: vec![
            tr_en(
                "Windows kullanıcı adı & profil yolları",
                "Windows username & profile paths",
            )
            .into(),
            tr_en("Bilgisayar adı (Hostname)", "Computer name (Hostname)").into(),
            tr_en("Yerel ağ IP adresleri (LAN IP)", "Private LAN IP addresses").into(),
            tr_en(
                "E-posta adresleri & Windows SID",
                "Email addresses & Windows SID",
            )
            .into(),
        ],
    }
}

pub fn save_diagnostic_report_file(markdown: &str) -> (bool, String, String) {
    let username = std::env::var("USERNAME").unwrap_or_default();
    let computer = std::env::var("COMPUTERNAME").unwrap_or_default();
    let safe_md = redact_personal_data(markdown, &username, &computer);

    let dir: PathBuf = home_dir().join("Documents").join("CoreOptimizer_Reports");
    if let Err(e) = fs::create_dir_all(&dir) {
        return (false, String::new(), e.to_string());
    }
    let fname = format!(
        "CoreOptimizer-Report-{}.md",
        Local::now().format("%Y%m%d-%H%M%S")
    );
    let path = dir.join(fname);
    match fs::write(&path, safe_md.as_bytes()) {
        Ok(()) => {
            let p_str = path.to_string_lossy().to_string();
            (
                true,
                p_str.clone(),
                tr_en_string(
                    format!("Teşhis raporu kaydedildi: {p_str}"),
                    format!("Diagnostic report saved: {p_str}"),
                ),
            )
        }
        Err(e) => (false, String::new(), e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_username_paths_sid_ip_email_and_hostname() {
        let sample = r#"Path: C:\Users\AhmetYilmaz\AppData\Local\Crash.dmp
Host: DESKTOP-99XYZ01 at 192.168.1.42 and 10.0.0.15
Account: ahmetyilmaz / ahmet@example.com
Task: OneDrive-S-1-5-21-1833344767-3606533002-1585154317-1001"#;

        let out = redact_personal_data(sample, "AhmetYilmaz", "DESKTOP-99XYZ01");
        assert!(out.contains(r"C:\Users\[USER]\AppData\Local\Crash.dmp"));
        assert!(!out.contains("AhmetYilmaz"));
        assert!(!out.contains("ahmetyilmaz"));
        assert!(!out.contains("DESKTOP-99XYZ01"));
        assert!(!out.contains("192.168.1.42"));
        assert!(!out.contains("10.0.0.15"));
        assert!(!out.contains("ahmet@example.com"));
        assert!(!out.contains("S-1-5-21-1833344767"));
        assert!(out.contains("[PC]"));
        assert!(out.contains("[LAN-IP]"));
        assert!(out.contains("[EMAIL]"));
        assert!(out.contains("[SID]"));
    }
}
