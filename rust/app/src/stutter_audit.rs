use std::collections::BTreeMap;

use chrono::Local;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::i18n::{tr_en, tr_en_string};
use crate::scanner::{get_available_drives, read_live_cpu_ram};
use crate::sensors::read_thermal_snapshot;
use crate::win_helpers::run_hidden_output;

#[derive(Debug, Clone, Deserialize)]
pub struct RawWinEvent {
    pub log: String,
    pub time: String,
    pub id: u32,
    pub level: u8,
    pub provider: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct StutterIncident {
    pub incident_id: String,
    pub category: String,
    pub category_label: String,
    pub severity: String, // "critical" | "warn" | "info"
    pub title: String,
    pub plain_cause: String,
    pub fix_hint: String,
    pub action_kind: String, // e.g. "open_tool:drivers", "nav:dns", "run_capsule:gaming", "nav:cleanup", "open_tool:thermal", "open_tool:integrity"
    pub action_label: String,
    pub event_id: u32,
    pub provider: String,
    pub log_name: String,
    pub count: usize,
    pub last_seen: String,
    pub culprit: String,
    pub sample_messages: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LiveRiskSignal {
    pub signal_id: String,
    pub severity: String, // "critical" | "warn" | "ok"
    pub label: String,
    pub value: String,
    pub detail: String,
    pub action_kind: String,
    pub action_label: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct StutterAuditReport {
    pub ok: bool,
    pub window_hours: u32,
    pub scanned_at: String,
    pub stability_score: i64,
    pub overall_severity: String, // "ok" | "warn" | "critical"
    pub verdict_title: String,
    pub verdict_subtitle: String,
    pub top_culprit_summary: String,
    pub total_events_inspected: usize,
    pub critical_count: usize,
    pub warning_count: usize,
    pub noise_filtered_count: usize,
    pub category_counts: BTreeMap<String, usize>,
    pub live_signals: Vec<LiveRiskSignal>,
    pub incidents: Vec<StutterIncident>,
    pub noise_summary: Vec<Value>,
}

fn fetch_windows_events(window_hours: u32) -> Vec<RawWinEvent> {
    if !cfg!(windows) {
        return Vec::new();
    }
    let hrs = window_hours.clamp(1, 336);
    let ps = format!(
        r#"[Console]::OutputEncoding=[System.Text.Encoding]::UTF8
$OutputEncoding=[System.Text.Encoding]::UTF8
$ErrorActionPreference='SilentlyContinue'
$since=(Get-Date).AddHours(-{hrs})
$out=[System.Collections.Generic.List[object]]::new()
foreach ($cfg in @(@{{L='System';Lv=@(1,2,3);Max=140}}, @{{L='Application';Lv=@(1,2);Max=80}})) {{
  $evts = Get-WinEvent -FilterHashtable @{{LogName=$cfg.L; StartTime=$since; Level=$cfg.Lv}} -MaxEvents $cfg.Max
  foreach ($e in $evts) {{
    $raw = if ($e.Message) {{ ($e.Message -replace '\s+',' ').Trim() }} else {{ '' }}
    if ($raw.Length -gt 280) {{ $raw = $raw.Substring(0, 280) + '...' }}
    $out.Add([pscustomobject]@{{
      log = $cfg.L
      time = $e.TimeCreated.ToString('yyyy-MM-dd HH:mm:ss')
      id = [int]$e.Id
      level = [int]$e.Level
      provider = [string]$e.ProviderName
      message = $raw
    }})
  }}
}}
if ($out.Count -eq 0) {{ '[]' }} else {{ $out | ConvertTo-Json -Compress -Depth 3 }}"#
    );

    let (ok, stdout, _) = run_hidden_output(
        &[
            "powershell",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            &ps,
        ],
        10.0,
    );
    if !ok || stdout.trim().is_empty() {
        return Vec::new();
    }
    let parsed: Value = match serde_json::from_str(stdout.trim()) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let rows = match parsed {
        Value::Array(arr) => arr,
        obj @ Value::Object(_) => vec![obj],
        _ => return Vec::new(),
    };
    rows.into_iter()
        .filter_map(|v| serde_json::from_value::<RawWinEvent>(v).ok())
        .collect()
}

pub fn extract_culprit_name(provider: &str, msg: &str) -> String {
    // Match Turkish/English faulting app or service name
    let patterns = [
        r"(?i)(?:Hatalı uygulama adı|Faulting application name|Uygulama|Application)\s*:\s*([A-Za-z0-9._-]+\.exe)",
        r"(?i)([A-Za-z0-9._-]+\.exe)",
        r"(?i)(Windows\.Gaming\.GameBar\.[A-Za-z0-9.]+)",
        r"(?i)^([^\s,.:;]+(?:\s+[^\s,.:;]+){0,3})\s+hizmet",
        r"(?i)The\s+([^\r\n.]+?)\s+service",
    ];
    for pat in patterns {
        if let Ok(re) = Regex::new(pat)
            && let Some(caps) = re.captures(msg)
            && let Some(m) = caps.get(1)
        {
            let s = m.as_str().trim();
            if !s.is_empty() && s.len() <= 64 {
                return s.to_string();
            }
        }
    }
    provider.to_string()
}

#[derive(Debug, Clone)]
struct ClassifiedEvent {
    rule_key: String,
    category: &'static str,
    category_label: String,
    severity: &'static str,
    title: String,
    plain_cause: String,
    fix_hint: String,
    action_kind: &'static str,
    action_label: String,
    culprit: String,
    is_noise: bool,
}

fn classify_event(ev: &RawWinEvent) -> Option<ClassifiedEvent> {
    let prov = ev.provider.to_ascii_lowercase();
    let msg_low = ev.message.to_ascii_lowercase();
    let culprit = extract_culprit_name(&ev.provider, &ev.message);

    // 0) Known benign Windows noise: DistributedCOM 10016
    if prov.contains("distributedcom") && ev.id == 10016 {
        return Some(ClassifiedEvent {
            rule_key: "noise_dcom_10016".into(),
            category: "noise",
            category_label: tr_en("Windows Gürültüsü", "Windows Noise").into(),
            severity: "info",
            title: tr_en(
                "DistributedCOM 10016 (Zararsız İzin Kaydı)",
                "DistributedCOM 10016 (Benign Permission Event)",
            )
            .into(),
            plain_cause: tr_en(
                "Microsoft tarafından zararsız olarak belgelenmiş standart Windows izni kaydıdır; kasmaya yol açmaz.",
                "Standard Windows permission log documented by Microsoft as benign; does not cause stutter.",
            )
            .into(),
            fix_hint: tr_en("İşlem gerekmez.", "No action needed.").into(),
            action_kind: "",
            action_label: String::new(),
            culprit: "DistributedCOM".into(),
            is_noise: true,
        });
    }

    // 1) GPU Driver Timeout / TDR (Display 4101, nvlddmkm, amdkmdag, dxgkrnl)
    if (prov.contains("display") && ev.id == 4101)
        || prov.contains("nvlddmkm")
        || prov.contains("amdkmdag")
        || prov.contains("amdwddmg")
        || prov.contains("igfx")
        || (prov.contains("dxgkrnl") && ev.level <= 2)
    {
        return Some(ClassifiedEvent {
            rule_key: format!("gpu_tdr_{}_{}", ev.provider, ev.id),
            category: "gpu",
            category_label: tr_en("GPU / Sürücü", "GPU / Driver").into(),
            severity: "critical",
            title: tr_en_string(
                format!("Ekran Kartı Sürücüsü Sıfırlandı ({} • Event {})", ev.provider, ev.id),
                format!("GPU Driver Timeout / Reset ({} • Event {})", ev.provider, ev.id),
            ),
            plain_cause: tr_en(
                "Ekran kartı sürücüsü yanıt vermeyi kesti ve Windows tarafından sıfırlandı (TDR). Oyunlarda 2–5 sn donma, siyah ekran veya doğrudan çökme oluşturur.",
                "The graphics driver stopped responding and was reset by Windows (TDR). Causes 2–5s freezes, black screens, or game crashes.",
            )
            .into(),
            fix_hint: tr_en(
                "Ekran kartı sürücüsünü güncelleyin ve GPU sıcaklık/güç değerlerini kontrol edin.",
                "Update your GPU driver and inspect GPU temperature/power stability.",
            )
            .into(),
            action_kind: "open_tool:drivers",
            action_label: tr_en("Sürücüleri Kontrol Et", "Check Drivers").into(),
            culprit,
            is_noise: false,
        });
    }

    // 2) Kernel-Power 41 / BugCheck / Unexpected Shutdown (BSOD / Power Drop)
    if (prov.contains("kernel-power") && ev.id == 41)
        || (prov.contains("bugcheck") && ev.id == 1001)
        || (prov.contains("wer-systemerrorreporting") && ev.id == 1001)
        || (prov.contains("eventlog") && ev.id == 6008)
    {
        return Some(ClassifiedEvent {
            rule_key: format!("kernel_power_{}", ev.id),
            category: "power",
            category_label: tr_en("Güç / Çökme", "Power / BSOD").into(),
            severity: "critical",
            title: tr_en_string(
                format!("Ani Yeniden Başlama / Mavi Ekran (Event {})", ev.id),
                format!("Unexpected Shutdown / BSOD (Event {})", ev.id),
            ),
            plain_cause: tr_en(
                "Sistem düzgün kapanmadan aniden kesildi veya mavi ekran verdi. Genellikle aşırı ısınma, kararsız RAM/XMP profili veya güç kaynağı dalgalanmasından kaynaklanır.",
                "System rebooted unexpectedly or hit a BSOD. Commonly caused by overheating, unstable RAM/XMP settings, or power drops.",
            )
            .into(),
            fix_hint: tr_en(
                "Termal sensörleri ve sistem dosyası bütünlüğünü doğrulayın.",
                "Inspect thermal readings and verify Windows system integrity.",
            )
            .into(),
            action_kind: "open_tool:thermal",
            action_label: tr_en("Isı & Fanı Kontrol Et", "Check Thermal").into(),
            culprit: ev.provider.clone(),
            is_noise: false,
        });
    }

    // 3) Disk / NVMe / SATA I/O Stall (disk, stornvme, storahci, ntfs, volmgr)
    if (prov == "disk"
        || prov.contains("stornvme")
        || prov.contains("storahci")
        || prov.contains("iastor")
        || prov == "ntfs"
        || prov.contains("volmgr"))
        && matches!(ev.id, 7 | 11 | 51 | 55 | 129 | 153 | 157 | 161)
    {
        return Some(ClassifiedEvent {
            rule_key: format!("disk_io_{}_{}", ev.provider, ev.id),
            category: "disk",
            category_label: tr_en("Disk / SSD I/O", "Disk / SSD I/O").into(),
            severity: if matches!(ev.id, 7 | 55 | 129 | 153) {
                "critical"
            } else {
                "warn"
            },
            title: tr_en_string(
                format!("Disk / SSD I/O Gecikmesi veya Yeniden Deneme ({} • Event {})", ev.provider, ev.id),
                format!("Disk / SSD I/O Stall or Retry ({} • Event {})", ev.provider, ev.id),
            ),
            plain_cause: tr_en(
                "Depolama sürücüsü bir okuma/yazma isteğine zamanında yanıt veremedi. Oyun yüklemelerinde ve masaüstünde belirgin saniyelik donmalara (stutter) yol açar.",
                "Storage controller failed to complete an I/O request in time. Causes noticeable freezes during asset loading and desktop use.",
            )
            .into(),
            fix_hint: tr_en(
                "C: diskinde en az %15–20 boş alan açın ve sistem bütünlüğünü tarayın.",
                "Free at least 15–20% space on C: drive and run system integrity verification.",
            )
            .into(),
            action_kind: "nav:cleanup",
            action_label: tr_en("Disk Temizlemeye Git", "Open Disk Cleanup").into(),
            culprit: ev.provider.clone(),
            is_noise: false,
        });
    }

    // 4) CPU Thermal Throttle / WHEA Hardware Error
    if prov.contains("whea-logger") || (prov.contains("kernel-processor-power") && ev.id == 37) {
        return Some(ClassifiedEvent {
            rule_key: format!("cpu_whea_{}", ev.id),
            category: "thermal",
            category_label: tr_en("CPU / Termal", "CPU / Thermal").into(),
            severity: if ev.level <= 2 { "critical" } else { "warn" },
            title: tr_en_string(
                format!("İşlemci Donanım / Frekans Kısıtlaması ({} • Event {})", ev.provider, ev.id),
                format!("CPU Hardware / Frequency Throttling ({} • Event {})", ev.provider, ev.id),
            ),
            plain_cause: tr_en(
                "İşlemci veya PCIe veri yolu donanım uyarısı (WHEA) ya da firmware kaynaklı hız kısıtlaması kaydetti. FPS düşüşü ve mikro takılma üretir.",
                "Processor or PCIe bus logged a hardware warning (WHEA) or firmware speed throttling, causing FPS drops and micro-stutter.",
            )
            .into(),
            fix_hint: tr_en(
                "Soğutma profilini 'Performans' yapın ve CPU/GPU sıcaklıklarını izleyin.",
                "Switch cooling profile to 'Performans' and monitor CPU/GPU temps.",
            )
            .into(),
            action_kind: "open_tool:thermal",
            action_label: tr_en("Isı & Fan Eğrisini Aç", "Open Thermal").into(),
            culprit: ev.provider.clone(),
            is_noise: false,
        });
    }

    // 5) Application Crash / Hang (1000, 1002, .NET 1026)
    if (prov.contains("application error") && ev.id == 1000)
        || (prov.contains("application hang") && ev.id == 1002)
        || (prov.contains(".net runtime") && ev.id == 1026)
    {
        let is_hang = ev.id == 1002;
        return Some(ClassifiedEvent {
            rule_key: format!("app_crash_{}_{}", culprit.to_ascii_lowercase(), ev.id),
            category: "crash",
            category_label: tr_en("Uygulama Çökmesi", "App Crash").into(),
            severity: if is_hang { "warn" } else { "critical" },
            title: if is_hang {
                tr_en_string(
                    format!("{culprit} Yanıt Vermeyi Kesti (Donma • Event 1002)"),
                    format!("{culprit} Stopped Responding (Hang • Event 1002)"),
                )
            } else {
                tr_en_string(
                    format!("{culprit} Uygulaması Çöktü (Event {})", ev.id),
                    format!("{culprit} Crashed Unexpectedly (Event {})", ev.id),
                )
            },
            plain_cause: tr_en_string(
                format!(
                    "'{culprit}' süreci beklenmedik bir hata vererek kapandı veya dondu. Sık tekrarlanıyorsa eksik sistem DLL'i, sürücü çakışması veya bellek baskısı olabilir."
                ),
                format!(
                    "Process '{culprit}' crashed or hung unexpectedly. Repeated crashes often point to corrupt runtime files, driver conflict, or RAM pressure."
                ),
            ),
            fix_hint: tr_en(
                "Windows sistem dosyalarını doğrulayın ve sürücü güncelliğini kontrol edin.",
                "Verify Windows core files and check driver freshness.",
            )
            .into(),
            action_kind: "open_tool:integrity",
            action_label: tr_en("Sistem Bütünlüğünü Tara", "Check Integrity").into(),
            culprit,
            is_noise: false,
        });
    }

    // 6) Network / DNS Timeout / Adapter Reset
    if (prov.contains("dns-client") && ev.id == 1014)
        || prov.contains("wlan-autoconfig")
        || prov.contains("ndis")
        || prov.contains("tcpip")
        || prov.contains("rt640")
        || prov.contains("e1dexpress")
        || prov.contains("netwtw")
    {
        return Some(ClassifiedEvent {
            rule_key: format!("net_{}_{}", ev.provider, ev.id),
            category: "network",
            category_label: tr_en("Ağ & Ping", "Network & Ping").into(),
            severity: if ev.level <= 2 { "warn" } else { "info" },
            title: if ev.id == 1014 {
                tr_en(
                    "DNS İsim Çözümleme Zaman Aşımı (Event 1014)",
                    "DNS Resolution Timeout (Event 1014)",
                )
                .into()
            } else {
                tr_en_string(
                    format!("Ağ Bağdaştırıcısı / TCP Kesintisi ({} • Event {})", ev.provider, ev.id),
                    format!("Network Adapter / TCP Stall ({} • Event {})", ev.provider, ev.id),
                )
            },
            plain_cause: tr_en(
                "DNS sunucusu veya ağ bağdaştırıcısı kısa süreli yanıt vermedi. Online oyunlarda ani ping sıçraması (lag spike) ve sayfa açılışında takılma yaratır.",
                "DNS server or network adapter temporarily timed out, causing lag spikes in online games and page load pauses.",
            )
            .into(),
            fix_hint: tr_en(
                "Akıllı DNS & Bağlantı Kalitesi panelinden en hızlı DNS'i test edip uygulayın.",
                "Run Smart DNS & Connection Quality test and switch to the fastest server.",
            )
            .into(),
            action_kind: "nav:dns",
            action_label: tr_en("Akıllı DNS & Ping Testi", "Open Smart DNS").into(),
            culprit: ev.provider.clone(),
            is_noise: false,
        });
    }

    // 7) Xbox Game Bar / DCOM Timeout (10010)
    if prov.contains("distributedcom") && ev.id == 10010 {
        let is_gamebar = msg_low.contains("gamebar") || msg_low.contains("gaming");
        return Some(ClassifiedEvent {
            rule_key: if is_gamebar {
                "dcom_gamebar_10010".into()
            } else {
                format!("dcom_10010_{}", culprit.to_ascii_lowercase())
            },
            category: "service",
            category_label: if is_gamebar {
                tr_en("Oyun / Game Bar", "Gaming / Game Bar").into()
            } else {
                tr_en("Arka Plan Servisi", "Background Service").into()
            },
            severity: "warn",
            title: if is_gamebar {
                tr_en(
                    "Xbox Game Bar Arka Plan Zaman Aşımı (DCOM 10010)",
                    "Xbox Game Bar Background Timeout (DCOM 10010)",
                )
                .into()
            } else {
                tr_en_string(
                    format!("Arka Plan DCOM Bileşeni Yanıt Vermedi ({culprit})"),
                    format!("Background DCOM Component Timed Out ({culprit})"),
                )
            },
            plain_cause: if is_gamebar {
                tr_en(
                    "Windows Xbox Game Bar servisi zaman aşımına uğrayarak arka planda tekrar tekrar başlatılmayı denedi. Oyunlarda mikro takılmaya sebep olabilir.",
                    "Windows Xbox Game Bar PresenceServer repeatedly timed out in the background, which can trigger micro-stutters during gaming.",
                )
                .into()
            } else {
                tr_en(
                    "Bir Windows arka plan DCOM bileşeni zaman aşımına uğradı.",
                    "A Windows background DCOM server failed to register within the timeout window.",
                )
                .into()
            },
            fix_hint: if is_gamebar {
                tr_en(
                    "Oyun Modu ile Xbox Game DVR'ı kapatarak bu arka plan döngüsünü durdurun.",
                    "Switch to Gaming Mode to disable Xbox Game DVR and stop this background loop.",
                )
                .into()
            } else {
                tr_en(
                    "Sistem dosyası bütünlüğünü doğrulayarak servis kayıtlarını kontrol edin.",
                    "Check Windows system integrity to verify service registrations.",
                )
                .into()
            },
            action_kind: if is_gamebar {
                "run_capsule:gaming"
            } else {
                "open_tool:integrity"
            },
            action_label: if is_gamebar {
                tr_en("Oyun Modunu Aç", "Open Gaming Mode").into()
            } else {
                tr_en("Sistem Bütünlüğü", "Check Integrity").into()
            },
            culprit,
            is_noise: false,
        });
    }

    // 8) Service Control Manager Failures (7000, 7001, 7009, 7023, 7031, 7034)
    if prov.contains("service control manager")
        && matches!(ev.id, 7000 | 7001 | 7009 | 7023 | 7031 | 7034)
    {
        return Some(ClassifiedEvent {
            rule_key: format!("scm_{}_{}", culprit.to_ascii_lowercase(), ev.id),
            category: "service",
            category_label: tr_en("Windows Servisi", "Windows Service").into(),
            severity: "warn",
            title: tr_en_string(
                format!("Arka Plan Servisi Hata Verdi: {culprit} (Event {})", ev.id),
                format!("Background Service Failed: {culprit} (Event {})", ev.id),
            ),
            plain_cause: tr_en_string(
                format!(
                    "'{culprit}' servisi başlatılırken zaman aşımına uğradı veya beklenmedik şekilde sonlandı. Açılış süresini uzatır ve arka planda tekrar deneme yükü oluşturur."
                ),
                format!(
                    "Service '{culprit}' timed out or terminated unexpectedly, slowing boot time and causing background retry overhead."
                ),
            ),
            fix_hint: tr_en(
                "Uygulamalar sekmesinden gereksiz arka plan yardımcılarını gözden geçirin.",
                "Review unnecessary background helpers in Apps.",
            )
            .into(),
            action_kind: "open_tool:bloat",
            action_label: tr_en("Arka Plan Yükünü Gör", "Inspect Background Load").into(),
            culprit,
            is_noise: false,
        });
    }

    // 9) Volume Shadow Copy (VSS 8193)
    if prov == "vss" && ev.id == 8193 {
        return Some(ClassifiedEvent {
            rule_key: "vss_8193".into(),
            category: "service",
            category_label: tr_en("Gölge Kopya / Yedek", "Shadow Copy / VSS").into(),
            severity: "info",
            title: tr_en(
                "Birim Gölge Kopyası (VSS) Hatası (Event 8193)",
                "Volume Shadow Copy (VSS) Error (Event 8193)",
            )
            .into(),
            plain_cause: tr_en(
                "Windows geri yükleme noktası veya arka plan yedeklemesi sırasında VSS servisi hata verdi. C: diskinin çok dolu olması bu hatayı tetikleyebilir.",
                "Windows Volume Shadow Copy failed during a snapshot attempt. Low free space on C: drive can trigger this error.",
            )
            .into(),
            fix_hint: tr_en(
                "C: diskinde boş alan açın ve Sistem Bütünlüğü taraması yapın.",
                "Free up space on C: drive and verify System Integrity.",
            )
            .into(),
            action_kind: "nav:cleanup",
            action_label: tr_en("C: Disk Alanı Aç", "Clean C: Drive").into(),
            culprit: "VSS".into(),
            is_noise: false,
        });
    }

    // Ignore other low-impact warnings unless Critical (Level 1)
    if ev.level == 1 {
        return Some(ClassifiedEvent {
            rule_key: format!("crit_{}_{}", ev.provider, ev.id),
            category: "power",
            category_label: tr_en("Kritik Sistem", "Critical System").into(),
            severity: "critical",
            title: tr_en_string(
                format!("Kritik Sistem Olayı ({} • Event {})", ev.provider, ev.id),
                format!("Critical System Event ({} • Event {})", ev.provider, ev.id),
            ),
            plain_cause: tr_en(
                "Windows kritik düzeyde bir sistem hatası kaydetti.",
                "Windows logged a critical-level system error.",
            )
            .into(),
            fix_hint: tr_en(
                "Sistem Bütünlüğü ve Sürücüler sekmelerini kontrol edin.",
                "Check System Integrity and Drivers tabs.",
            )
            .into(),
            action_kind: "open_tool:integrity",
            action_label: tr_en("Sistem Bütünlüğü", "Check Integrity").into(),
            culprit,
            is_noise: false,
        });
    }

    None
}

fn collect_live_signals() -> Vec<LiveRiskSignal> {
    let mut signals = Vec::new();
    let (cpu_pct, _, _, ram_used_gb, ram_total_gb, ram_pct) = read_live_cpu_ram();
    let drives = get_available_drives();
    let th = read_thermal_snapshot(false);

    if let Some(c_drv) = drives
        .iter()
        .find(|d| d.is_system)
        .or_else(|| drives.first())
    {
        let (sev, detail) = if c_drv.used_pct >= 88.0 {
            (
                "warn",
                tr_en_string(
                    format!(
                        "SSD %{:.0} dolu ({:.1} GB boş) — %85 üstü doluluk SLC önbelleğini daraltıp anlık yazma takılmalarına (stutter) yol açar.",
                        c_drv.used_pct, c_drv.free_gb
                    ),
                    format!(
                        "SSD is {:.0}% full ({:.1} GB free) — above 85% shrinks SLC cache and can cause write micro-stutters.",
                        c_drv.used_pct, c_drv.free_gb
                    ),
                ),
            )
        } else {
            (
                "ok",
                tr_en_string(
                    format!("SSD boş alanı sağlıklı ({:.1} GB boş).", c_drv.free_gb),
                    format!("SSD headroom is healthy ({:.1} GB free).", c_drv.free_gb),
                ),
            )
        };
        signals.push(LiveRiskSignal {
            signal_id: "live_ssd_headroom".into(),
            severity: sev.into(),
            label: tr_en("C: SSD Boş Alan Baskısı", "C: SSD Headroom").into(),
            value: tr_en_string(
                format!("%{:.0} dolu ({:.1} GB boş)", c_drv.used_pct, c_drv.free_gb),
                format!("{:.0}% used ({:.1} GB free)", c_drv.used_pct, c_drv.free_gb),
            ),
            detail,
            action_kind: if sev == "ok" { "" } else { "nav:cleanup" }.into(),
            action_label: if sev == "ok" {
                String::new()
            } else {
                tr_en("C: Alan Aç", "Free C: Space").into()
            },
        });
    }

    let cpu_sev = if cpu_pct >= 82.0 {
        "critical"
    } else if cpu_pct >= 55.0 {
        "warn"
    } else {
        "ok"
    };
    signals.push(LiveRiskSignal {
        signal_id: "live_cpu".into(),
        severity: cpu_sev.into(),
        label: tr_en("Anlık CPU Yükü", "Live CPU Load").into(),
        value: tr_en_string(format!("%{cpu_pct:.0}"), format!("{cpu_pct:.0}%")),
        detail: if cpu_sev == "ok" {
            tr_en(
                "İşlemci yükü sakin, anlık darboğaz yok.",
                "CPU load is calm with no bottleneck.",
            )
            .into()
        } else {
            tr_en(
                "Arka plan CPU yükü yüksek — yoğun uygulamaları veya Performans Modlarını kontrol edin.",
                "Background CPU load is elevated — check heavy apps or enable a Performance Mode.",
            )
            .into()
        },
        action_kind: if cpu_sev == "ok" {
            ""
        } else {
            "open_tool:bloat"
        }
        .into(),
        action_label: if cpu_sev == "ok" {
            String::new()
        } else {
            tr_en("Yükü İncele", "Inspect Load").into()
        },
    });

    let ram_sev = if ram_pct >= 86.0 {
        "critical"
    } else if ram_pct >= 72.0 {
        "warn"
    } else {
        "ok"
    };
    signals.push(LiveRiskSignal {
        signal_id: "live_ram".into(),
        severity: ram_sev.into(),
        label: tr_en("Anlık RAM Baskısı", "Live RAM Pressure").into(),
        value: format!("{ram_used_gb:.1} / {ram_total_gb:.1} GB (%{ram_pct:.0})"),
        detail: if ram_sev == "ok" {
            tr_en("Bellek rahat, disk takas (pagefile) takılması riski düşük.", "Memory has plenty of headroom; low pagefile stutter risk.").into()
        } else {
            tr_en(
                "RAM baskısı yüksek — Windows diske takas (paging) yaparken anlık donmalar oluşabilir.",
                "High RAM pressure — Windows paging to disk can trigger frame drops.",
            )
            .into()
        },
        action_kind: if ram_sev == "ok" { "" } else { "open_health_modal" }.into(),
        action_label: if ram_sev == "ok" {
            String::new()
        } else {
            tr_en("RAM Rahatlat", "Trim RAM").into()
        },
    });

    let gpu_t = th.gpu_temp_c;
    let th_sev = if gpu_t.is_some_and(|t| t >= 82.0) || th.cpu_temp_c >= 82.0 {
        "critical"
    } else if gpu_t.is_some_and(|t| t >= 70.0) || th.cpu_temp_c >= 70.0 {
        "warn"
    } else {
        "ok"
    };
    let th_val = match gpu_t {
        Some(g) => format!("GPU {:.0} °C • CPU ~{:.0} °C", g, th.cpu_temp_c),
        None => format!("CPU ~{:.0} °C", th.cpu_temp_c),
    };
    signals.push(LiveRiskSignal {
        signal_id: "live_thermal".into(),
        severity: th_sev.into(),
        label: tr_en("Termal Darboğaz Riski", "Thermal Throttle Risk").into(),
        value: th_val,
        detail: if th_sev == "ok" {
            tr_en(
                "Sıcaklıklar ideal aralıkta, termal hız düşümü beklenmiyor.",
                "Temperatures are cool; no thermal throttling expected.",
            )
            .into()
        } else {
            tr_en(
                "Yüksek sıcaklık işlemci/GPU frekansını düşürüp FPS dalgalanmasına yol açabilir.",
                "High temperature may throttle CPU/GPU clocks and cause FPS drops.",
            )
            .into()
        },
        action_kind: if th_sev == "ok" {
            ""
        } else {
            "open_tool:thermal"
        }
        .into(),
        action_label: if th_sev == "ok" {
            String::new()
        } else {
            tr_en("Fan Profilini Aç", "Open Cooling").into()
        },
    });

    signals
}

pub fn analyze_raw_events(
    raw_events: &[RawWinEvent],
    window_hours: u32,
    live_signals: Vec<LiveRiskSignal>,
) -> StutterAuditReport {
    let mut grouped: BTreeMap<String, StutterIncident> = BTreeMap::new();
    let mut noise_grouped: BTreeMap<String, (String, u32, usize, String)> = BTreeMap::new();
    let mut noise_filtered_count = 0usize;

    for ev in raw_events {
        let Some(cls) = classify_event(ev) else {
            continue;
        };
        if cls.is_noise {
            noise_filtered_count += 1;
            let entry = noise_grouped
                .entry(cls.rule_key)
                .or_insert_with(|| (cls.title.clone(), ev.id, 0, ev.time.clone()));
            entry.2 += 1;
            continue;
        }
        let inc = grouped
            .entry(cls.rule_key.clone())
            .or_insert_with(|| StutterIncident {
                incident_id: cls.rule_key.clone(),
                category: cls.category.into(),
                category_label: cls.category_label,
                severity: cls.severity.into(),
                title: cls.title,
                plain_cause: cls.plain_cause,
                fix_hint: cls.fix_hint,
                action_kind: cls.action_kind.into(),
                action_label: cls.action_label,
                event_id: ev.id,
                provider: ev.provider.clone(),
                log_name: ev.log.clone(),
                count: 0,
                last_seen: ev.time.clone(),
                culprit: cls.culprit,
                sample_messages: Vec::new(),
            });
        inc.count += 1;
        if inc.sample_messages.len() < 3 && !ev.message.is_empty() {
            let line = format!("[{}] {}", ev.time, ev.message);
            if !inc.sample_messages.contains(&line) {
                inc.sample_messages.push(line);
            }
        }
    }

    let mut incidents: Vec<StutterIncident> = grouped.into_values().collect();
    let sev_rank = |s: &str| match s {
        "critical" => 0,
        "warn" => 1,
        _ => 2,
    };
    incidents.sort_by(|a, b| {
        (
            sev_rank(&a.severity),
            std::cmp::Reverse(a.count),
            std::cmp::Reverse(&a.last_seen),
        )
            .cmp(&(
                sev_rank(&b.severity),
                std::cmp::Reverse(b.count),
                std::cmp::Reverse(&b.last_seen),
            ))
    });

    let mut category_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut critical_count = 0usize;
    let mut warning_count = 0usize;
    let mut score: i64 = 100;
    let mut crash_penalty: i64 = 0;

    for inc in &incidents {
        *category_counts.entry(inc.category.clone()).or_insert(0) += inc.count;
        if inc.severity == "critical" {
            critical_count += 1;
        } else if inc.severity == "warn" {
            warning_count += 1;
        }
        match inc.category.as_str() {
            "gpu" => score -= 22,
            "power" => score -= 25,
            "disk" => score -= 18,
            "thermal" => score -= 18,
            "crash" => {
                let p = 8;
                if crash_penalty < 20 {
                    let add = p.min(20 - crash_penalty);
                    crash_penalty += add;
                    score -= add;
                }
            }
            "network" => score -= 6,
            "service" => score -= if inc.severity == "warn" { 5 } else { 2 },
            _ => {}
        }
    }

    for sig in &live_signals {
        if sig.severity == "critical" {
            score -= 10;
        } else if sig.severity == "warn" {
            score -= 6;
        }
    }
    let stability_score = score.clamp(15, 100);

    let overall_severity = if critical_count > 0 || stability_score < 60 {
        "critical"
    } else if warning_count > 0 || stability_score < 85 {
        "warn"
    } else {
        "ok"
    };

    let (verdict_title, verdict_subtitle, top_culprit_summary) = if let Some(top) =
        incidents.first()
    {
        let title = if overall_severity == "critical" {
            tr_en_string(
                format!(
                    "{} Kritik Takılma / Çökme Suçlusu Tespit Edildi",
                    critical_count.max(1)
                ),
                format!(
                    "{} Critical Stutter / Crash Culprit(s) Detected",
                    critical_count.max(1)
                ),
            )
        } else {
            tr_en_string(
                format!(
                    "{} Olası Takılma / Arka Plan Uyarısı Bulundu",
                    incidents.len()
                ),
                format!(
                    "{} Potential Stutter / Background Warning(s) Found",
                    incidents.len()
                ),
            )
        };
        let sub = tr_en_string(
            format!(
                "Son {} saatte {} olay incelendi • En öne çıkan: {} (×{} kez, son: {}).",
                window_hours,
                raw_events.len(),
                top.title,
                top.count,
                top.last_seen
            ),
            format!(
                "Inspected {} events over the last {}h • Top culprit: {} (×{}, last: {}).",
                raw_events.len(),
                window_hours,
                top.title,
                top.count,
                top.last_seen
            ),
        );
        let top_sum = format!("{} — {}", top.title, top.plain_cause);
        (title, sub, top_sum)
    } else {
        let title = tr_en(
            "Olay Günlüğü Temiz — Kritik Çökme veya Takılma Yok",
            "Event Log Clean — No Critical Crashes or Stutters",
        )
        .to_string();
        let sub = tr_en_string(
            format!(
                "Son {} saatte incelenen {} Windows kaydında GPU sıfırlaması, disk takılması veya kritik çökme tespit edilmedi.",
                window_hours,
                raw_events.len()
            ),
            format!(
                "No GPU resets, disk stalls, or critical crashes found across {} Windows logs in the last {}h.",
                raw_events.len(),
                window_hours
            ),
        );
        let top_sum = tr_en(
            "Sistem olay günlüğünde belirgin bir kasma suçlusu görünmüyor.",
            "No obvious stutter culprit detected in Windows Event Logs.",
        )
        .to_string();
        (title, sub, top_sum)
    };

    let noise_summary: Vec<Value> = noise_grouped
        .into_values()
        .map(|(title, eid, cnt, last)| {
            json!({
                "title": title,
                "event_id": eid,
                "count": cnt,
                "last_seen": last,
            })
        })
        .collect();

    StutterAuditReport {
        ok: true,
        window_hours,
        scanned_at: Local::now().format("%H:%M:%S").to_string(),
        stability_score,
        overall_severity: overall_severity.into(),
        verdict_title,
        verdict_subtitle,
        top_culprit_summary,
        total_events_inspected: raw_events.len(),
        critical_count,
        warning_count,
        noise_filtered_count,
        category_counts,
        live_signals,
        incidents,
        noise_summary,
    }
}

/// Recomputes score, counts, severity, and localized verdict fields while excluding
/// already-resolved incidents, keeping `rep.incidents` intact so items can still be reopened.
pub fn apply_resolved_filter(
    rep: &mut StutterAuditReport,
    resolved_keys: &std::collections::HashSet<String>,
) {
    if resolved_keys.is_empty() {
        return;
    }
    let active: Vec<&StutterIncident> = rep
        .incidents
        .iter()
        .filter(|inc| {
            let k = inc.incident_id.trim();
            !k.is_empty() && !resolved_keys.contains(k)
        })
        .collect();
    if active.len() == rep.incidents.len() {
        return;
    }

    let mut score: i64 = 100;
    let mut crash_penalty: i64 = 0;
    let mut critical_count = 0usize;
    let mut warning_count = 0usize;

    for inc in &active {
        if inc.severity == "critical" {
            critical_count += 1;
        } else if inc.severity == "warn" {
            warning_count += 1;
        }
        match inc.category.as_str() {
            "gpu" => score -= 22,
            "power" => score -= 25,
            "disk" => score -= 18,
            "thermal" => score -= 18,
            "crash" => {
                if crash_penalty < 20 {
                    let add = 8i64.min(20 - crash_penalty);
                    crash_penalty += add;
                    score -= add;
                }
            }
            "network" => score -= 6,
            "service" => score -= if inc.severity == "warn" { 5 } else { 2 },
            _ => {}
        }
    }
    for sig in &rep.live_signals {
        if sig.severity == "critical" {
            score -= 10;
        } else if sig.severity == "warn" {
            score -= 6;
        }
    }

    rep.stability_score = score.clamp(15, 100);
    rep.critical_count = critical_count;
    rep.warning_count = warning_count;
    rep.overall_severity = if critical_count > 0 || rep.stability_score < 60 {
        "critical"
    } else if warning_count > 0 || rep.stability_score < 85 {
        "warn"
    } else {
        "ok"
    }
    .into();

    if let Some(top) = active.first() {
        rep.verdict_title = if rep.overall_severity == "critical" {
            tr_en_string(
                format!(
                    "{} Kritik Takılma / Çökme Suçlusu Tespit Edildi",
                    critical_count.max(1)
                ),
                format!(
                    "{} Critical Stutter / Crash Culprit(s) Detected",
                    critical_count.max(1)
                ),
            )
        } else {
            tr_en_string(
                format!("{} Olası Takılma / Arka Plan Uyarısı Bulundu", active.len()),
                format!(
                    "{} Potential Stutter / Background Warning(s) Found",
                    active.len()
                ),
            )
        };
        rep.verdict_subtitle = tr_en_string(
            format!(
                "Son {} saatte {} olay incelendi • En öne çıkan: {} (×{} kez, son: {}).",
                rep.window_hours, rep.total_events_inspected, top.title, top.count, top.last_seen
            ),
            format!(
                "Inspected {} events over the last {}h • Top culprit: {} (×{}, last: {}).",
                rep.total_events_inspected, rep.window_hours, top.title, top.count, top.last_seen
            ),
        );
        rep.top_culprit_summary = format!("{} — {}", top.title, top.plain_cause);
    } else {
        rep.verdict_title = tr_en(
            "Olay Günlüğü Temiz — Kritik Çökme veya Takılma Yok",
            "Event Log Clean — No Critical Crashes or Stutters",
        )
        .to_string();
        rep.verdict_subtitle = tr_en_string(
            format!(
                "Son {} saatte incelenen {} Windows kaydında GPU sıfırlaması, disk takılması veya kritik çökme tespit edilmedi.",
                rep.window_hours, rep.total_events_inspected
            ),
            format!(
                "No GPU resets, disk stalls, or critical crashes found across {} Windows logs in the last {}h.",
                rep.total_events_inspected, rep.window_hours
            ),
        );
        rep.top_culprit_summary = tr_en(
            "Sistem olay günlüğünde belirgin bir kasma suçlusu görünmüyor.",
            "No obvious stutter culprit detected in Windows Event Logs.",
        )
        .to_string();
    }
}

pub fn run_stutter_audit(window_hours: u32) -> StutterAuditReport {
    let hrs = window_hours.clamp(24, 168);
    let raw = fetch_windows_events(hrs);
    let live = collect_live_signals();
    analyze_raw_events(&raw, hrs, live)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_gpu_tdr_and_filters_dcom_10016_noise() {
        let sample = vec![
            RawWinEvent {
                log: "System".into(),
                time: "2026-12-07 20:10:00".into(),
                id: 10016,
                level: 3,
                provider: "Microsoft-Windows-DistributedCOM".into(),
                message: "uygulamaya özgü izin ayarları".into(),
            },
            RawWinEvent {
                log: "System".into(),
                time: "2026-12-07 21:05:00".into(),
                id: 4101,
                level: 3,
                provider: "Display".into(),
                message:
                    "Display driver nvlddmkm stopped responding and has successfully recovered."
                        .into(),
            },
            RawWinEvent {
                log: "Application".into(),
                time: "2026-12-07 22:00:00".into(),
                id: 1000,
                level: 2,
                provider: "Application Error".into(),
                message: "Hatalı uygulama adı: Valorant-Win64-Shipping.exe, sürüm: 1.0".into(),
            },
        ];

        let rep = analyze_raw_events(&sample, 72, Vec::new());
        assert!(rep.ok);
        assert_eq!(rep.noise_filtered_count, 1);
        assert_eq!(rep.incidents.len(), 2);
        assert_eq!(rep.critical_count, 2);
        // Both are critical with count=1; newest timestamp (22:00 crash) sorts first
        assert_eq!(rep.incidents[0].category, "crash");
        assert_eq!(rep.incidents[0].culprit, "Valorant-Win64-Shipping.exe");
        assert_eq!(rep.incidents[1].category, "gpu");
    }

    #[test]
    fn extracts_turkish_and_english_exe_names() {
        assert_eq!(
            extract_culprit_name(
                "Application Error",
                "Hatalı uygulama adı: CoreOptimizer.exe, sürüm: 0.0.0.0"
            ),
            "CoreOptimizer.exe"
        );
        assert_eq!(
            extract_culprit_name(
                "Application Error",
                "Faulting application name: cs2.exe, version: 0.0.0.0"
            ),
            "cs2.exe"
        );
    }
}
