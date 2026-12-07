use std::time::{SystemTime, UNIX_EPOCH};

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::backup_manager::{
    create_backup_snapshot, delete_backup_snapshot, list_backup_snapshots, restore_backup_snapshot,
};
use crate::i18n::{fmt_thousands, tr_en, tr_en_string};
use crate::scanner::{JunkCategory, ScanResult, SystemSpecs, clean_temp_and_caches, format_bytes};
use crate::settings_store::{load_settings, save_setting, save_settings};
use crate::win_helpers::{
    DNS_PROVIDERS, POWER_BALANCED, POWER_HIGH, POWER_SAVER, apply_windows_dns,
    benchmark_dns_providers, get_active_network_dns, get_active_power_scheme, hidden_command,
    identify_dns_provider, is_valid_ipv4, read_hkcu_dword, read_hkcu_str, read_hklm_dword,
    run_hidden_command, set_active_power_scheme, write_hkcu_dword, write_hkcu_str,
};

pub const PROFILE_GAMING: &str = "gaming";
pub const PROFILE_BALANCED: &str = "balanced";
pub const PROFILE_QUIET: &str = "quiet";

const OPT_VALIDITY_SEC: f64 = 7.0 * 24.0 * 3600.0;

fn now_epoch_f64() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

pub fn normalize_profile_key(profile_name: &str) -> String {
    match profile_name.trim().to_lowercase().as_str() {
        "gaming" | "oyun & maksimum fps" | "gaming & max fps" => PROFILE_GAMING.to_string(),
        "quiet" | "sessiz & güç tasarrufu" | "sessiz & pil tasarrufu" | "quiet & power saver" => {
            PROFILE_QUIET.to_string()
        }
        _ => PROFILE_BALANCED.to_string(),
    }
}

pub fn get_profile_display_name(profile_name: &str) -> String {
    match normalize_profile_key(profile_name).as_str() {
        PROFILE_GAMING => tr_en("Oyun & Maksimum FPS", "Gaming & Max FPS").to_string(),
        PROFILE_QUIET => tr_en("Sessiz & Güç Tasarrufu", "Quiet & Power Saver").to_string(),
        _ => tr_en("Üretkenlik & Dengeli", "Balanced & Productivity").to_string(),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AIOptimizationItem {
    pub opt_id: String,
    pub category: String,
    pub title: String,
    pub current_state: String,
    pub recommended_state: String,
    pub impact_gain: String,
    pub impact_level: String,
    pub description: String,
    pub already_optimal: bool,
    pub can_auto_apply: bool,
    pub action_kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AIAnalysisSnapshot {
    pub profile_name: String,
    pub current_score: i64,
    pub potential_score: i64,
    pub hardware_summary: String,
    pub items: Vec<AIOptimizationItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationDryRunChange {
    pub key: String,
    pub category: String,
    pub name: String,
    pub current_value: String,
    pub target_value: String,
    pub already_optimal: bool,
    pub status_label: String,
    pub reversible: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationDryRunPreview {
    pub opt_id: String,
    pub title: String,
    pub profile_name: String,
    pub items: Vec<OptimizationDryRunChange>,
    pub will_change_count: usize,
    pub already_optimal_count: usize,
    pub total_checks: usize,
    pub estimated_cache_bytes: u64,
    pub estimated_cache_human: String,
    pub estimated_cache_files: u64,
    pub reversible: bool,
    pub reversibility_summary: String,
}

fn extract_ram_mhz(specs: Option<&SystemSpecs>) -> Option<i64> {
    let s = specs?;
    let re = Regex::new(r"(\d{3,4})\s*MHz").ok()?;
    re.captures(&s.ram_total)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse::<i64>().ok())
}

pub fn analyze_ai_optimizations(
    profile_name: &str,
    specs: Option<&SystemSpecs>,
    scan_result: Option<&ScanResult>,
) -> AIAnalysisSnapshot {
    let profile_key = normalize_profile_key(profile_name);
    let profile_display = get_profile_display_name(&profile_key);

    let (active_guid, active_power_name) = get_active_power_scheme("", None);
    let game_mode = read_hkcu_dword(
        r"Software\Microsoft\GameBar",
        "AutoGameModeEnabled",
        Some(1),
    )
    .unwrap_or(1);
    let game_dvr_enabled =
        read_hkcu_dword(r"System\GameConfigStore", "GameDVR_Enabled", Some(1)).unwrap_or(1);
    let app_capture = read_hkcu_dword(
        r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
        "AppCaptureEnabled",
        Some(1),
    )
    .unwrap_or(1);
    let transparency = read_hkcu_dword(
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "EnableTransparency",
        Some(1),
    )
    .unwrap_or(1);
    let min_animate = read_hkcu_str(r"Control Panel\Desktop\WindowMetrics", "MinAnimate", "1");
    let hags_val = read_hklm_dword(
        r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
        "HwSchMode",
        None,
    );

    let mut items = Vec::new();

    // 1) Power plan
    let (target_guid, target_label, action_kind, power_gain) = if profile_key == PROFILE_GAMING {
        (
            POWER_HIGH,
            tr_en("Yüksek Performans", "High Performance"),
            "set_power_high",
            tr_en("+%5-10 İşlemci Tepki Hızı", "+5-10% CPU Responsiveness"),
        )
    } else if profile_key == PROFILE_QUIET {
        (
            POWER_SAVER,
            tr_en("Güç Tasarrufu", "Power Saver"),
            "set_power_saver",
            tr_en("-%20 Boşta Güç & Fan Sesi", "-20% Idle Power & Fan Noise"),
        )
    } else {
        (
            POWER_BALANCED,
            tr_en("Dengeli", "Balanced"),
            "set_power_balanced",
            tr_en(
                "Dengeli CPU Boost & Verimlilik",
                "Balanced CPU Boost & Efficiency",
            ),
        )
    };
    let power_ok = active_guid == target_guid;
    items.push(AIOptimizationItem {
        opt_id: "ai_power_plan".into(),
        category: tr_en("Güç & İşlemci", "Power & CPU").into(),
        title: tr_en("Windows Güç Planı Profili", "Windows Power Plan Profile").into(),
        current_state: active_power_name,
        recommended_state: target_label.into(),
        impact_gain: power_gain.into(),
        impact_level: "Yüksek".into(),
        description: tr_en_string(
            format!("Seçili '{profile_display}' profili için işlemci frekans ve çekirdek park etme davranışını '{target_label}' planına geçirir."),
            format!("Switches Windows CPU frequency scaling and core parking to '{target_label}' for '{profile_display}'."),
        ),
        already_optimal: power_ok,
        can_auto_apply: true,
        action_kind: action_kind.into(),
    });

    // 2) RAM MHz / XMP check
    if let Some(ram_mhz) = extract_ram_mhz(specs)
        && ram_mhz <= 2666
    {
        let is_ryzen = specs
            .map(|s| s.cpu_name.to_ascii_lowercase().contains("ryzen"))
            .unwrap_or(false);
        let ryzen_tr = if is_ryzen {
            "AMD Ryzen işlemcilerde Infinity Fabric doğrudan RAM frekansıyla ölçeklenir. "
        } else {
            ""
        };
        let ryzen_en = if is_ryzen {
            "On AMD Ryzen CPUs, Infinity Fabric scales directly with RAM speed. "
        } else {
            ""
        };
        items.push(AIOptimizationItem {
            opt_id: "ai_ram_xmp".into(),
            category: tr_en("Bellek & Donanım", "Memory & Hardware").into(),
            title: tr_en("RAM Frekansı Düşük — BIOS XMP / D.O.C.P Önerisi", "Low RAM Speed — Enable BIOS XMP / D.O.C.P").into(),
            current_state: tr_en_string(format!("{ram_mhz} MHz (Temel JEDEC)"), format!("{ram_mhz} MHz (Base JEDEC)")),
            recommended_state: "3000–3600 MHz (D.O.C.P / XMP)".into(),
            impact_gain: tr_en("+%8-15 CPU & Oyun FPS", "+8-15% CPU & Gaming FPS").into(),
            impact_level: "Yüksek".into(),
            description: tr_en_string(
                format!("{ryzen_tr}Belleğiniz şu an {ram_mhz} MHz hızında çalışıyor. BIOS > Ai Tweaker / D.O.C.P profilini açmak ciddi performans artışı sağlar."),
                format!("{ryzen_en}Your RAM is running at {ram_mhz} MHz. Enabling XMP / D.O.C.P in BIOS unlocks substantial performance gains."),
            ),
            already_optimal: false,
            can_auto_apply: false,
            action_kind: "bios_xmp_info".into(),
        });
    }

    // 3) Game Mode
    let gm_enabled = game_mode == 1;
    items.push(AIOptimizationItem {
        opt_id: "ai_game_mode".into(),
        category: tr_en("Oyun & GPU", "Gaming & GPU").into(),
        title: tr_en("Windows Oyun Modu (Arka Plan Kesintisi Engelleme)", "Windows Game Mode (Prevent Background Interrupts)").into(),
        current_state: if gm_enabled { tr_en("Açık", "On") } else { tr_en("Kapalı", "Off") }.into(),
        recommended_state: tr_en("Açık (Etkin)", "On (Enabled)").into(),
        impact_gain: tr_en("Daha Stabil %1 Low FPS", "Smoother 1% Low FPS").into(),
        impact_level: "Orta".into(),
        description: tr_en(
            "Oyun ve yoğun tam ekran uygulamalarda Windows Update bildirimlerini ve arka plan görev kesintilerini minimize ederek kare süresi dalgalanmalarını azaltır.",
            "Minimizes Windows Update notifications and background task interruptions during games and fullscreen apps for steadier frametimes.",
        ).into(),
        already_optimal: gm_enabled,
        can_auto_apply: true,
        action_kind: "enable_game_mode".into(),
    });

    // 3b) Game DVR
    let dvr_off = game_dvr_enabled == 0 && app_capture == 0;
    let want_dvr_off = profile_key == PROFILE_GAMING || profile_key == PROFILE_QUIET;
    items.push(AIOptimizationItem {
        opt_id: "ai_game_dvr".into(),
        category: tr_en("Oyun & GPU", "Gaming & GPU").into(),
        title: tr_en("Xbox Game DVR Arka Plan Video Kaydı", "Xbox Game DVR Background Recording").into(),
        current_state: if dvr_off {
            tr_en("Kapalı (Optimize)", "Off (Optimal)")
        } else {
            tr_en("Açık (Arka Plan Kaydı)", "On (Background Capture)")
        }.into(),
        recommended_state: if want_dvr_off {
            tr_en("Kapalı (FPS & GPU Kazancı)", "Off (FPS & GPU Gain)")
        } else {
            tr_en("Kapalı Önerilir", "Off Recommended")
        }.into(),
        impact_gain: tr_en("+%5-12 CPU/GPU & Daha Akıcı Kare Süresi", "+5-12% CPU/GPU & Smoother Frametimes").into(),
        impact_level: if want_dvr_off { "Yüksek" } else { "Orta" }.into(),
        description: tr_en(
            "Xbox Game DVR açıkken arka planda sürekli video tamponlayarak CPU/GPU tüketir. Kapatıldığında tamamen geri alınabilir şekilde sistem yükünü düşürür.",
            "When enabled, Xbox Game DVR continuously buffers video in the background, consuming CPU/GPU. Disabling it is 100% reversible.",
        ).into(),
        already_optimal: dvr_off,
        can_auto_apply: true,
        action_kind: "disable_game_dvr".into(),
    });

    // 4) Visual FX
    let want_fast_ui = profile_key == PROFILE_GAMING || profile_key == PROFILE_QUIET;
    if want_fast_ui {
        let ui_fast_now = transparency == 0 && min_animate == "0";
        items.push(AIOptimizationItem {
            opt_id: "ai_visual_fx".into(),
            category: tr_en("Arayüz & Tepki", "UI & Latency").into(),
            title: tr_en("Masaüstü Saydamlık ve Pencere Animasyon Optimizasyonu", "Desktop Transparency & Window Animation Tuning").into(),
            current_state: if ui_fast_now {
                tr_en("Performans Modu", "Performance Mode")
            } else {
                tr_en("Standart Efektler Açık", "Standard Effects On")
            }.into(),
            recommended_state: tr_en("Saydamlık & Animasyon Kapalı", "Transparency & Animations Off").into(),
            impact_gain: tr_en("Daha Akıcı Masaüstü & Düşük DWM Yükü", "Snappier Desktop & Lower DWM Load").into(),
            impact_level: "Orta".into(),
            description: tr_en(
                "Windows Acrylic saydamlık efektini ve pencere küçültme animasyonunu kapatarak DWM (Desktop Window Manager) GPU/RAM tüketimini azaltır.",
                "Disables Windows Acrylic transparency and minimize animations to lower Desktop Window Manager (DWM) GPU/RAM overhead.",
            ).into(),
            already_optimal: ui_fast_now,
            can_auto_apply: true,
            action_kind: "optimize_visuals".into(),
        });
    } else {
        let ui_std_now = transparency == 1 && min_animate == "1";
        items.push(AIOptimizationItem {
            opt_id: "ai_visual_fx".into(),
            category: tr_en("Arayüz & Tepki", "UI & Latency").into(),
            title: tr_en("Masaüstü Görsel Efekt Dengesi", "Desktop Visual Effects Balance").into(),
            current_state: if ui_std_now {
                tr_en("Standart Efektler Açık", "Standard Effects On")
            } else {
                tr_en("Performans Modu", "Performance Mode")
            }.into(),
            recommended_state: tr_en("Akıcı Standart Efektler", "Smooth Standard Effects").into(),
            impact_gain: tr_en("Konforlu Üretkenlik Arayüzü", "Comfortable Productivity UI").into(),
            impact_level: "Düşük".into(),
            description: tr_en(
                "Üretkenlik profili için modern Windows saydamlık ve pencere efektlerini açık tutar.",
                "Keeps modern Windows transparency and smooth window effects enabled for productivity.",
            ).into(),
            already_optimal: ui_std_now,
            can_auto_apply: true,
            action_kind: "restore_visuals".into(),
        });
    }

    // 5) GPU HAGS
    let hags_on = hags_val == Some(2);
    let gpu_label = specs
        .map(|s| s.gpu_name.clone())
        .unwrap_or_else(|| tr_en("Ekran Kartı", "Graphics Card").to_string());
    let g_tr: String = gpu_label.chars().take(26).collect();
    let g_en: String = gpu_label.chars().take(24).collect();
    items.push(AIOptimizationItem {
        opt_id: "ai_gpu_hags".into(),
        category: tr_en("Oyun & GPU", "Gaming & GPU").into(),
        title: tr_en_string(
            format!("GPU Donanım Hızlandırmalı Zamanlama ({g_tr})"),
            format!("Hardware-Accelerated GPU Scheduling ({g_en})"),
        ),
        current_state: if hags_on {
            tr_en("Etkin (HAGS=2)", "Enabled (HAGS=2)")
        } else {
            tr_en("Kapalı / Varsayılan", "Off / Default")
        }.into(),
        recommended_state: tr_en("Etkin (Windows Grafik Ayarları)", "Enabled (Windows Graphics Settings)").into(),
        impact_gain: tr_en("Düşük Giriş Gecikmesi (Latency)", "Lower Input Latency").into(),
        impact_level: "Orta".into(),
        description: tr_en(
            "GPU bellek zamanlamasını işlemciden ekran kartına aktararak CPU darboğazını azaltır. Windows Grafik Ayarları ekranını doğrudan açabilirsiniz.",
            "Offloads GPU memory scheduling from the CPU to the graphics card to reduce latency. Opens Windows Graphics Settings directly.",
        ).into(),
        already_optimal: hags_on,
        can_auto_apply: false,
        action_kind: "open_graphics".into(),
    });

    // 6) DNS flush
    let saved = load_settings();
    let now_ts = now_epoch_f64();
    let dns_flushed = (now_ts
        - saved
            .get("dns_flushed_at")
            .and_then(Value::as_f64)
            .unwrap_or(0.0))
        < OPT_VALIDITY_SEC;
    let temp_cleaned_recent = (now_ts
        - saved
            .get("temp_cleaned_at")
            .and_then(Value::as_f64)
            .unwrap_or(0.0))
        < OPT_VALIDITY_SEC;
    let temp_summary = saved
        .get("temp_summary")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let startup_reviewed = saved
        .get("startup_reviewed")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    items.push(AIOptimizationItem {
        opt_id: "ai_flush_dns".into(),
        category: tr_en("Ağ & Gecikme", "Network & Latency").into(),
        title: tr_en("DNS Çözümleyici Önbelleğini Yenile", "Flush DNS Resolver Cache").into(),
        current_state: if dns_flushed {
            tr_en("Temizlendi (Kayıtlı)", "Flushed (Saved)")
        } else {
            tr_en("Eski DNS kayıtları birikebilir", "Stale DNS entries may accumulate")
        }.into(),
        recommended_state: tr_en("Temiz DNS Önbelleği", "Clean DNS Cache").into(),
        impact_gain: tr_en("Daha Hızlı Alan Adı Çözümleme", "Faster Domain Resolution").into(),
        impact_level: "Düşük".into(),
        description: tr_en(
            "`ipconfig /flushdns` ile eski ve bozuk ağ yönlendirme kayıtlarını temizleyerek tarayıcı ve oyun sunucusu bağlantı gecikmelerini iyileştirir.",
            "Runs `ipconfig /flushdns` to clear stale routing records and improve browser and game server connection response.",
        ).into(),
        already_optimal: dns_flushed,
        can_auto_apply: true,
        action_kind: "flush_dns".into(),
    });

    // 7) Temp clean
    let junk_bytes = scan_result.map(|s| s.total_junk_bytes).unwrap_or(0);
    let junk_files = scan_result.map(|s| s.total_junk_files).unwrap_or(0);
    let temp_still_clean = temp_cleaned_recent && junk_bytes < 500 * 1024 * 1024;
    let junk_ok = temp_still_clean || junk_bytes < 150 * 1024 * 1024;
    let temp_cur_state = if temp_still_clean {
        if !temp_summary.is_empty() {
            tr_en_string(
                format!("Temizlendi ({temp_summary})"),
                format!("Cleaned ({temp_summary})"),
            )
        } else {
            tr_en(
                "Temizlendi (kilitli dosyalar korundu)",
                "Cleaned (locked files preserved)",
            )
            .to_string()
        }
    } else if scan_result.is_some() {
        let fb = format_bytes(junk_bytes);
        let nf = fmt_thousands(junk_files);
        tr_en_string(format!("{fb} ({nf} dosya)"), format!("{fb} ({nf} files)"))
    } else {
        tr_en("Tarama bekleniyor", "Awaiting scan").to_string()
    };
    let impact_gain_temp = if junk_bytes > 0 && !temp_still_clean {
        let fb = format_bytes(junk_bytes);
        tr_en_string(
            format!("+{fb} Boş SSD Alanı"),
            format!("+{fb} Free SSD Space"),
        )
    } else {
        tr_en("Temiz Disk", "Clean Disk").to_string()
    };
    items.push(AIOptimizationItem {
        opt_id: "ai_temp_clean".into(),
        category: tr_en("Depolama & Açılış", "Storage & Boot").into(),
        title: tr_en("Geçici Dosya & Uygulama Önbelleği Temizliği", "Temporary Files & App Cache Cleanup").into(),
        current_state: temp_cur_state,
        recommended_state: tr_en("< 150 MB Temiz Önbellek", "< 150 MB Clean Cache").into(),
        impact_gain: impact_gain_temp,
        impact_level: if junk_bytes >= 500 * 1024 * 1024 && !temp_still_clean { "Yüksek" } else { "Orta" }.into(),
        description: tr_en(
            "%TEMP%, tarayıcı ve geliştirici önbelleklerindeki kilitli olmayan dosyaları güvenle temizleyerek SSD boş alanını ve dosya sistemi tepkisini artırır.",
            "Safely removes unlocked files from %TEMP%, browser, and developer caches to reclaim SSD space and responsiveness.",
        ).into(),
        already_optimal: junk_ok,
        can_auto_apply: true,
        action_kind: "clean_temp".into(),
    });

    // 8) Startup
    let startup_cnt = scan_result.map(|s| s.startup_items.len()).unwrap_or(0);
    let startup_ok = startup_reviewed || startup_cnt <= 6;
    let startup_cur = if startup_reviewed {
        tr_en_string(
            format!("{startup_cnt} Kayıt (İncelendi • Kayıtlı)"),
            format!("{startup_cnt} Items (Reviewed • Saved)"),
        )
    } else if scan_result.is_some() {
        tr_en_string(
            format!("{startup_cnt} Başlangıç Kaydı"),
            format!("{startup_cnt} Startup Items"),
        )
    } else {
        tr_en("Kontrol ediliyor", "Checking").to_string()
    };
    items.push(AIOptimizationItem {
        opt_id: "ai_startup".into(),
        category: tr_en("Depolama & Açılış", "Storage & Boot").into(),
        title: tr_en("Başlangıç Uygulamalarını Sadeleştir", "Streamline Startup Applications").into(),
        current_state: startup_cur,
        recommended_state: tr_en("<= 6 Temel Uygulama", "<= 6 Essential Apps").into(),
        impact_gain: tr_en("~6-10 sn Daha Hızlı Açılış", "~6-10s Faster Boot Time").into(),
        impact_level: if !startup_ok { "Orta" } else { "Düşük" }.into(),
        description: tr_en(
            "Windows açılışında gereksiz çalışan uygulamaları kapatmak hem açılış süresini kısaltır hem de arka planda boşa harcanan RAM tüketimini düşürür.",
            "Disabling unnecessary startup apps shortens boot time and frees background RAM.",
        ).into(),
        already_optimal: startup_ok,
        can_auto_apply: false,
        action_kind: "open_startup".into(),
    });

    let optimal_count = items.iter().filter(|it| it.already_optimal).count();
    let base_score = ((optimal_count as f64 / items.len().max(1) as f64) * 100.0) as i64;
    let current_score = base_score.clamp(35, 98);
    let auto_fixable = items
        .iter()
        .filter(|it| !it.already_optimal && it.can_auto_apply)
        .count() as i64;
    let mut potential_score =
        (current_score + auto_fixable * 10 + if !power_ok { 8 } else { 0 }).min(98);
    if potential_score < current_score {
        potential_score = current_score;
    }

    let hardware_summary = if let Some(s) = specs {
        let cpu_short = s.cpu_name.split('(').next().unwrap_or(&s.cpu_name).trim();
        format!("{cpu_short}  •  {}  •  {}", s.gpu_name, s.ram_total)
    } else {
        tr_en("Donanım profili okunuyor...", "Reading hardware profile...").to_string()
    };

    AIAnalysisSnapshot {
        profile_name: profile_key,
        current_score,
        potential_score,
        hardware_summary,
        items,
    }
}

pub fn preview_optimization_changes(
    opt_id: Option<&str>,
    profile_name: &str,
    specs: Option<&SystemSpecs>,
    scan_result: Option<&ScanResult>,
) -> OptimizationDryRunPreview {
    let profile_key = normalize_profile_key(profile_name);
    let profile_display = get_profile_display_name(&profile_key);

    let snap = analyze_ai_optimizations(&profile_key, specs, scan_result);
    let targets: Vec<AIOptimizationItem> = if let Some(oid) = opt_id.filter(|s| !s.is_empty()) {
        snap.items
            .into_iter()
            .filter(|it| it.opt_id == oid)
            .collect()
    } else {
        snap.items
    };

    let cur_gm = read_hkcu_dword(
        r"Software\Microsoft\GameBar",
        "AutoGameModeEnabled",
        Some(1),
    )
    .unwrap_or(1);
    let cur_dvr =
        read_hkcu_dword(r"System\GameConfigStore", "GameDVR_Enabled", Some(1)).unwrap_or(1);
    let cur_cap = read_hkcu_dword(
        r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
        "AppCaptureEnabled",
        Some(1),
    )
    .unwrap_or(1);
    let cur_trans = read_hkcu_dword(
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "EnableTransparency",
        Some(1),
    )
    .unwrap_or(1);
    let cur_anim = read_hkcu_str(r"Control Panel\Desktop\WindowMetrics", "MinAnimate", "1");

    let (est_bytes, est_files) = scan_result
        .map(|sr| {
            let b: u64 = sr.junk_categories.iter().map(|c| c.total_bytes).sum();
            let f: u64 = sr.junk_categories.iter().map(|c| c.file_count).sum();
            (b, f)
        })
        .unwrap_or((0, 0));

    let mut preview_items = Vec::new();
    for it in &targets {
        let mut cur_val = it.current_state.clone();
        let mut tgt_val = it.recommended_state.clone();
        let mut rev = true;
        let mut detail = it.description.clone();

        match it.action_kind.as_str() {
            "enable_game_mode" => {
                cur_val = format!("AutoGameModeEnabled: {cur_gm}");
                tgt_val = "AutoGameModeEnabled: 1".to_string();
            }
            "disable_game_dvr" => {
                cur_val = format!("GameDVR_Enabled: {cur_dvr} • AppCapture: {cur_cap}");
                tgt_val = "GameDVR_Enabled: 0 • AppCapture: 0".to_string();
            }
            "restore_game_dvr" => {
                cur_val = format!("GameDVR_Enabled: {cur_dvr} • AppCapture: {cur_cap}");
                tgt_val = "GameDVR_Enabled: 1 • AppCapture: 1".to_string();
            }
            "optimize_visuals" => {
                cur_val = format!("Transparency: {cur_trans} • MinAnimate: {cur_anim}");
                tgt_val = "Transparency: 0 • MinAnimate: 0".to_string();
            }
            "restore_visuals" => {
                cur_val = format!("Transparency: {cur_trans} • MinAnimate: {cur_anim}");
                tgt_val = "Transparency: 1 • MinAnimate: 1".to_string();
            }
            "clean_temp" => {
                rev = false;
                let fb = format_bytes(est_bytes);
                let nf = fmt_thousands(est_files);
                detail = tr_en_string(
                    format!(
                        "Tahmini {fb} ({nf} geçici dosya) temizlenecek. Geri alınabilir kasa için Kapsül veya C: Disk Temizleme kullanın."
                    ),
                    format!("Estimated {fb} ({nf} temp files) will be cleaned."),
                );
            }
            _ if !it.can_auto_apply => {
                rev = true;
                detail = tr_en(
                    "Otomatik değişiklik yapmaz; ilgili Windows/BIOS rehberini açar.",
                    "Read-only guide; opens relevant Windows/BIOS setting.",
                )
                .to_string();
            }
            _ => {}
        }

        let status_label = if it.already_optimal {
            tr_en("Zaten Optimize", "Already Optimized")
        } else if !it.can_auto_apply {
            tr_en("Manuel Rehber", "Manual Guide")
        } else {
            tr_en("Değiştirilecek", "Will Change")
        };

        preview_items.push(OptimizationDryRunChange {
            key: it.opt_id.clone(),
            category: it.category.clone(),
            name: it.title.clone(),
            current_value: cur_val,
            target_value: tgt_val,
            already_optimal: it.already_optimal,
            status_label: status_label.to_string(),
            reversible: rev,
            detail,
        });
    }

    let will_change_count = preview_items.iter().filter(|x| !x.already_optimal).count();
    let already_optimal_count = preview_items.iter().filter(|x| x.already_optimal).count();
    let total_checks = preview_items.len();
    let all_rev = preview_items.iter().all(|x| x.reversible);
    let title = if targets.len() == 1 {
        targets[0].title.clone()
    } else {
        tr_en_string(
            format!("AI İnce Ayarları ({profile_display})"),
            format!("AI Fine Tuning ({profile_display})"),
        )
    };
    let reversibility_summary = if all_rev {
        tr_en(
            "Tüm ayar değişiklikleri öncesi otomatik Snapshot yedeği alınır (1 tıkla geri alınabilir).",
            "Automatic Snapshot backup is saved before changes (1-click reversible).",
        )
    } else {
        tr_en(
            "Kayıt defteri ve güç ayarları Snapshot ile geri alınabilir; geçici dosyalar temizlenir.",
            "Registry & power tweaks are snapshot-reversible; temp files are cleaned.",
        )
    }
    .to_string();

    OptimizationDryRunPreview {
        opt_id: opt_id
            .filter(|s| !s.is_empty())
            .unwrap_or("all")
            .to_string(),
        title,
        profile_name: profile_display,
        items: preview_items,
        will_change_count,
        already_optimal_count,
        total_checks,
        estimated_cache_bytes: est_bytes,
        estimated_cache_human: format_bytes(est_bytes),
        estimated_cache_files: est_files,
        reversible: all_rev,
        reversibility_summary,
    }
}

pub fn apply_ai_optimization(
    item: &AIOptimizationItem,
    scan_result: Option<&ScanResult>,
) -> (bool, String) {
    match item.action_kind.as_str() {
        "set_power_high" => {
            let (ok, err) = set_active_power_scheme(POWER_HIGH);
            if !ok {
                return (false, err);
            }
            (
                true,
                tr_en(
                    "Güç planı 'Yüksek Performans' olarak ayarlandı.",
                    "Power plan set to 'High Performance'.",
                )
                .into(),
            )
        }
        "set_power_balanced" => {
            let (ok, err) = set_active_power_scheme(POWER_BALANCED);
            if !ok {
                return (false, err);
            }
            (
                true,
                tr_en(
                    "Güç planı 'Dengeli' olarak ayarlandı.",
                    "Power plan set to 'Balanced'.",
                )
                .into(),
            )
        }
        "set_power_saver" => {
            let (ok, err) = set_active_power_scheme(POWER_SAVER);
            if !ok {
                return (false, err);
            }
            (
                true,
                tr_en(
                    "Güç planı 'Güç Tasarrufu' olarak ayarlandı.",
                    "Power plan set to 'Power Saver'.",
                )
                .into(),
            )
        }
        "enable_game_mode" => {
            let (ok, err) =
                write_hkcu_dword(r"Software\Microsoft\GameBar", "AutoGameModeEnabled", 1);
            if !ok {
                return (
                    false,
                    tr_en_string(
                        format!("Oyun Modu yazılamadı: {err}"),
                        format!("Failed to enable Game Mode: {err}"),
                    ),
                );
            }
            (
                true,
                tr_en(
                    "Windows Oyun Modu etkinleştirildi.",
                    "Windows Game Mode enabled.",
                )
                .into(),
            )
        }
        "disable_game_dvr" => {
            let (ok1, err1) = write_hkcu_dword(r"System\GameConfigStore", "GameDVR_Enabled", 0);
            let (ok2, err2) = write_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
                "AppCaptureEnabled",
                0,
            );
            if !(ok1 && ok2) {
                let err = [err1, err2]
                    .into_iter()
                    .filter(|e| !e.is_empty())
                    .collect::<Vec<_>>()
                    .join("; ");
                return (
                    false,
                    tr_en_string(
                        format!("Game DVR kapatılamadı: {err}"),
                        format!("Failed to disable Game DVR: {err}"),
                    ),
                );
            }
            (
                true,
                tr_en(
                    "Xbox Game DVR arka plan kaydı kapatıldı (geri alınabilir).",
                    "Xbox Game DVR background capture disabled (reversible).",
                )
                .into(),
            )
        }
        "restore_game_dvr" => {
            let (ok1, err1) = write_hkcu_dword(r"System\GameConfigStore", "GameDVR_Enabled", 1);
            let (ok2, err2) = write_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
                "AppCaptureEnabled",
                1,
            );
            if !(ok1 && ok2) {
                let err = [err1, err2]
                    .into_iter()
                    .filter(|e| !e.is_empty())
                    .collect::<Vec<_>>()
                    .join("; ");
                return (
                    false,
                    tr_en_string(
                        format!("Game DVR geri yüklenemedi: {err}"),
                        format!("Failed to restore Game DVR: {err}"),
                    ),
                );
            }
            (
                true,
                tr_en(
                    "Xbox Game DVR varsayılan ayarına geri yüklendi.",
                    "Xbox Game DVR restored to default.",
                )
                .into(),
            )
        }
        "optimize_visuals" => {
            let (ok1, err1) = write_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "EnableTransparency",
                0,
            );
            let (ok2, err2) =
                write_hkcu_str(r"Control Panel\Desktop\WindowMetrics", "MinAnimate", "0");
            if !(ok1 && ok2) {
                let err = [err1, err2]
                    .into_iter()
                    .filter(|e| !e.is_empty())
                    .collect::<Vec<_>>()
                    .join("; ");
                return (
                    false,
                    tr_en_string(
                        format!("Görsel efektler güncellenemedi: {err}"),
                        format!("Failed to update visual effects: {err}"),
                    ),
                );
            }
            (
                true,
                tr_en(
                    "Saydamlık ve pencere animasyonları performans moduna alındı.",
                    "Transparency and animations set to performance mode.",
                )
                .into(),
            )
        }
        "restore_visuals" => {
            let (ok1, err1) = write_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "EnableTransparency",
                1,
            );
            let (ok2, err2) =
                write_hkcu_str(r"Control Panel\Desktop\WindowMetrics", "MinAnimate", "1");
            if !(ok1 && ok2) {
                let err = [err1, err2]
                    .into_iter()
                    .filter(|e| !e.is_empty())
                    .collect::<Vec<_>>()
                    .join("; ");
                return (
                    false,
                    tr_en_string(
                        format!("Görsel efektler geri yüklenemedi: {err}"),
                        format!("Failed to restore visual effects: {err}"),
                    ),
                );
            }
            (
                true,
                tr_en(
                    "Standart Windows görsel efektleri geri yüklendi.",
                    "Standard Windows visual effects restored.",
                )
                .into(),
            )
        }
        "flush_dns" => flush_dns_cache(),
        "clean_temp" => {
            let fallback_cats = vec![JunkCategory {
                name: "Kullanıcı Geçici (%TEMP%)".into(),
                path: std::env::temp_dir().to_string_lossy().to_string(),
                total_bytes: 0,
                file_count: 0,
            }];
            let cats = scan_result
                .filter(|s| !s.junk_categories.is_empty())
                .map(|s| s.junk_categories.as_slice())
                .unwrap_or(&fallback_cats);
            let (deleted, freed) = clean_temp_and_caches(cats);
            let summary = format!("{} / {} dosya", format_bytes(freed), fmt_thousands(deleted));
            let mut m = Map::new();
            m.insert("temp_cleaned_at".into(), json!(now_epoch_f64()));
            m.insert("temp_summary".into(), json!(summary));
            save_settings(m);
            (
                true,
                format!(
                    "{} geçici dosya temizlendi ({} dosya).",
                    format_bytes(freed),
                    fmt_thousands(deleted)
                ),
            )
        }
        "open_graphics" => {
            let _ = hidden_command("cmd")
                .args(["/C", "start", "", "ms-settings:display-advancedgraphics"])
                .spawn();
            (true, "Windows Grafik Ayarları (HAGS) açıldı.".into())
        }
        "open_startup" => {
            let _ = hidden_command("cmd")
                .args(["/C", "start", "", "ms-settings:startupapps"])
                .spawn();
            save_setting("startup_reviewed", json!(true));
            (true, "Windows Başlangıç Uygulamaları açıldı.".into())
        }
        "open_storage" => {
            let _ = hidden_command("cmd")
                .args(["/C", "start", "", "ms-settings:storagesense"])
                .spawn();
            (true, "Windows Depolama Temizliği açıldı.".into())
        }
        "bios_xmp_info" => (
            true,
            "BIOS'a girip (Del/F2) Ai Tweaker > D.O.C.P / XMP profilini etkinleştirmeniz önerilir."
                .into(),
        ),
        _ => (
            false,
            tr_en("Bilinmeyen aksiyon.", "Unknown action.").into(),
        ),
    }
}

fn get_active_dns_snapshot_summary() -> Option<Value> {
    for snap in list_backup_snapshots() {
        if snap.capsule_id == "smart_dns"
            && !snap.reverted
            && let Some(Value::Object(dns_b)) = snap.before_state.get("dns_backup")
        {
            return Some(json!({
                "snapshot_id": snap.snapshot_id,
                "created_at": snap.created_at,
                "label": snap.label,
                "adapter_name": dns_b.get("adapter_name").and_then(Value::as_str).unwrap_or(""),
                "is_dhcp": dns_b.get("is_dhcp").and_then(Value::as_bool).unwrap_or(true),
                "servers": dns_b.get("servers").cloned().unwrap_or_else(|| json!([])),
            }));
        }
    }
    None
}

pub fn get_smart_dns_status() -> Value {
    let net = get_active_network_dns();
    let active_snap = get_active_dns_snapshot_summary();
    let providers: Vec<Value> = DNS_PROVIDERS
        .iter()
        .map(|p| {
            json!({
                "id": p.id,
                "name": p.name,
                "primary": p.primary,
                "secondary": p.secondary,
                "tagline": tr_en(p.tag_tr, p.tag_en),
                "accent": p.accent,
            })
        })
        .collect();
    let mut obj = serde_json::to_value(&net).unwrap_or_else(|_| json!({}));
    if let Some(m) = obj.as_object_mut() {
        m.insert("active_snapshot".into(), active_snap.unwrap_or(Value::Null));
        m.insert("providers".into(), Value::Array(providers));
        m.insert(
            "network_latency".into(),
            crate::network_quality::get_network_latency_status(),
        );
    }
    obj
}

pub fn run_smart_dns_benchmark() -> Value {
    let net = get_active_network_dns();
    let cur_ip = if net.ok {
        net.servers.first().cloned().unwrap_or_default()
    } else {
        String::new()
    };
    let mut bench = benchmark_dns_providers(
        &["google.com", "cloudflare.com", "microsoft.com"],
        1.4,
        &cur_ip,
    );
    if let Some(m) = bench.as_object_mut() {
        m.insert(
            "network".into(),
            serde_json::to_value(&net).unwrap_or(Value::Null),
        );
        m.insert(
            "active_snapshot".into(),
            get_active_dns_snapshot_summary().unwrap_or(Value::Null),
        );
    }
    bench
}

pub fn apply_smart_dns_provider(
    provider_id: Option<&str>,
    primary: &str,
    secondary: &str,
    label: &str,
) -> (bool, String, String, Value) {
    let cur = get_active_network_dns();
    if !cur.ok || cur.adapter_name.is_empty() {
        let err = if !cur.error.is_empty() {
            cur.error
        } else {
            tr_en(
                "Aktif ağ bağdaştırıcısı bulunamadı.",
                "Active network adapter not found.",
            )
            .to_string()
        };
        return (false, err, String::new(), get_smart_dns_status());
    }

    let mut servers = Vec::new();
    let mut prov_label = label.trim().to_string();
    if let Some(pid) = provider_id.filter(|s| !s.trim().is_empty()) {
        let low = pid.trim().to_ascii_lowercase();
        if let Some(p) = DNS_PROVIDERS.iter().find(|p| p.id == low) {
            servers.push(p.primary.to_string());
            servers.push(p.secondary.to_string());
            if prov_label.is_empty() {
                prov_label = p.name.to_string();
            }
        }
    }
    if servers.is_empty() {
        for ip in [primary, secondary] {
            let s = ip.trim().to_string();
            if is_valid_ipv4(&s) && !servers.contains(&s) {
                servers.push(s);
            }
        }
        if prov_label.is_empty() && !servers.is_empty() {
            prov_label = identify_dns_provider(&servers).1;
        }
    }
    if servers.is_empty() {
        return (
            false,
            tr_en(
                "Geçerli bir DNS sağlayıcısı veya IPv4 adresi seçilmedi.",
                "No valid DNS provider or IPv4 address selected.",
            )
            .to_string(),
            String::new(),
            get_smart_dns_status(),
        );
    }

    let old_desc = if cur.is_dhcp {
        tr_en("Otomatik (DHCP)", "Automatic (DHCP)").to_string()
    } else if !cur.servers.is_empty() {
        cur.servers.join(", ")
    } else {
        tr_en("Özel", "Custom").to_string()
    };

    let mut before_state = Map::new();
    before_state.insert(
        "dns_backup".into(),
        json!({
            "adapter_name": cur.adapter_name,
            "interface_index": cur.interface_index,
            "is_dhcp": cur.is_dhcp,
            "servers": cur.servers,
            "provider_name": cur.provider_name,
        }),
    );

    let snap_label = tr_en_string(
        format!("🌐 Akıllı DNS: {prov_label} ({})", cur.adapter_name),
        format!("🌐 Smart DNS: {prov_label} ({})", cur.adapter_name),
    );
    let joined_new = servers.join(", ");
    let snap = create_backup_snapshot(
        &snap_label,
        "smart_dns",
        Some(before_state),
        vec![
            tr_en_string(
                format!(
                    "Bağdaştırıcı ({}): {old_desc} → {prov_label} ({joined_new})",
                    cur.adapter_name
                ),
                format!(
                    "Adapter ({}): {old_desc} → {prov_label} ({joined_new})",
                    cur.adapter_name
                ),
            ),
            tr_en(
                "DNS Önbelleği → Yenilendi (ipconfig /flushdns)",
                "DNS Cache → Flushed (ipconfig /flushdns)",
            )
            .to_string(),
        ],
    );

    let (ok, msg) = apply_windows_dns(&cur.adapter_name, Some(&servers), false);
    if !ok {
        delete_backup_snapshot(&snap.snapshot_id);
        return (false, msg, String::new(), get_smart_dns_status());
    }

    let mut m = Map::new();
    m.insert("dns_flushed_at".into(), json!(now_epoch_f64()));
    m.insert("smart_dns_last_snapshot_id".into(), json!(snap.snapshot_id));
    m.insert(
        "smart_dns_active_provider".into(),
        json!(provider_id.unwrap_or(&prov_label)),
    );
    save_settings(m);
    (true, msg, snap.snapshot_id, get_smart_dns_status())
}

pub fn revert_smart_dns(snapshot_id: &str, to_auto: bool) -> (bool, String, Value) {
    if !to_auto {
        let mut target_sid = snapshot_id.trim().to_string();
        if target_sid.is_empty()
            && let Some(active) = get_active_dns_snapshot_summary()
            && let Some(sid) = active.get("snapshot_id").and_then(Value::as_str)
        {
            target_sid = sid.to_string();
        }
        if !target_sid.is_empty() {
            let (ok, msg) = restore_backup_snapshot(&target_sid);
            if ok {
                let mut m = Map::new();
                m.insert("dns_flushed_at".into(), json!(now_epoch_f64()));
                m.insert("smart_dns_last_snapshot_id".into(), json!(""));
                save_settings(m);
            }
            return (ok, msg, get_smart_dns_status());
        }
    }

    let cur = get_active_network_dns();
    if !cur.ok || cur.adapter_name.is_empty() {
        let err = if !cur.error.is_empty() {
            cur.error
        } else {
            tr_en(
                "Aktif ağ bağdaştırıcısı bulunamadı.",
                "Active network adapter not found.",
            )
            .to_string()
        };
        return (false, err, get_smart_dns_status());
    }
    let (ok, msg) = apply_windows_dns(&cur.adapter_name, None, true);
    if ok {
        let mut m = Map::new();
        m.insert("dns_flushed_at".into(), json!(now_epoch_f64()));
        m.insert("smart_dns_active_provider".into(), json!("dhcp"));
        save_settings(m);
    }
    (ok, msg, get_smart_dns_status())
}

pub fn flush_dns_cache() -> (bool, String) {
    if !cfg!(windows) {
        return (
            false,
            tr_en(
                "DNS önbelleği temizleme yalnızca Windows'ta desteklenir.",
                "DNS flush is only supported on Windows.",
            )
            .into(),
        );
    }
    let (ok, _, err) = run_hidden_command(&["ipconfig", "/flushdns"], 8.0);
    if !ok {
        return (
            false,
            tr_en_string(
                format!("DNS önbelleği temizlenemedi: {err}"),
                format!("Failed to flush DNS cache: {err}"),
            ),
        );
    }
    save_setting("dns_flushed_at", json!(now_epoch_f64()));
    (
        true,
        tr_en(
            "DNS çözümleyici önbelleği başarıyla temizlendi.",
            "DNS resolver cache flushed successfully.",
        )
        .into(),
    )
}
