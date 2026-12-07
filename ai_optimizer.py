from __future__ import annotations

import os
import re
import sys
import tempfile
import time
from dataclasses import dataclass
from typing import Any, Dict, List, Optional, Sequence, Tuple

from backup_manager import (
    create_backup_snapshot,
    delete_backup_snapshot,
    list_backup_snapshots,
    restore_backup_snapshot,
)
from i18n import L
from scanner import JunkCategory, ScanResult, SystemSpecs, clean_temp_and_caches, format_bytes
from settings_store import load_settings, save_settings
from win_system_helpers import (
    DNS_PROVIDERS,
    POWER_BALANCED,
    POWER_HIGH,
    POWER_SAVER,
    apply_windows_dns,
    benchmark_dns_providers,
    get_active_network_dns,
    get_active_power_scheme as _get_active_power_scheme,
    get_logger,
    identify_dns_provider,
    is_valid_ipv4,
    read_hkcu_dword as _read_hkcu_dword,
    read_hkcu_str as _read_hkcu_str,
    read_hklm_dword as _read_hklm_dword,
    run_hidden_command,
    set_active_power_scheme,
    write_hkcu_dword as _write_hkcu_dword,
    write_hkcu_str as _write_hkcu_str,
)

_log = get_logger("ai_optimizer")

# Dile bağımsız sabit profil anahtarları (görünen metinler i18n.L üzerinden üretilir)
PROFILE_GAMING = "gaming"
PROFILE_BALANCED = "balanced"
PROFILE_QUIET = "quiet"

_LEGACY_PROFILE_ALIASES = {
    PROFILE_GAMING: PROFILE_GAMING,
    PROFILE_BALANCED: PROFILE_BALANCED,
    PROFILE_QUIET: PROFILE_QUIET,
    "oyun & maksimum fps": PROFILE_GAMING,
    "gaming & max fps": PROFILE_GAMING,
    "üretkenlik & dengeli": PROFILE_BALANCED,
    "dengeli & üretkenlik": PROFILE_BALANCED,
    "balanced & productivity": PROFILE_BALANCED,
    "sessiz & güç tasarrufu": PROFILE_QUIET,
    "sessiz & pil tasarrufu": PROFILE_QUIET,
    "quiet & power saver": PROFILE_QUIET,
}

_OPT_VALIDITY_SEC = 7 * 24 * 3600  # 7 gün geçerli optimizasyon kaydı


def normalize_profile_key(profile_name: str) -> str:
    """Eski Türkçe/İngilizce profil etiketlerini veya sabit anahtarları güvenle normalize eder."""
    key = str(profile_name or "").strip().lower()
    return _LEGACY_PROFILE_ALIASES.get(key, PROFILE_BALANCED)


def get_profile_display_name(profile_name: str) -> str:
    """Profil sabit anahtarı için aktif dile (TR/EN) uygun görünen adı döndürür."""
    key = normalize_profile_key(profile_name)
    if key == PROFILE_GAMING:
        return L("Oyun & Maksimum FPS", "Gaming & Max FPS")
    if key == PROFILE_QUIET:
        return L("Sessiz & Güç Tasarrufu", "Quiet & Power Saver")
    return L("Üretkenlik & Dengeli", "Balanced & Productivity")


@dataclass(frozen=True)
class AIOptimizationItem:
    opt_id: str
    category: str
    title: str
    current_state: str
    recommended_state: str
    impact_gain: str
    impact_level: str  # "Yüksek" | "Orta" | "Düşük"
    description: str
    already_optimal: bool
    can_auto_apply: bool
    action_kind: str


@dataclass(frozen=True)
class AIAnalysisSnapshot:
    profile_name: str
    current_score: int
    potential_score: int
    hardware_summary: str
    items: Tuple[AIOptimizationItem, ...]


def _extract_ram_mhz(specs: Optional[SystemSpecs]) -> Optional[int]:
    if specs is None:
        return None
    m = re.search(r"(\d{3,4})\s*MHz", specs.ram_total)
    return int(m.group(1)) if m else None


def analyze_ai_optimizations(
    profile_name: str,
    specs: Optional[SystemSpecs],
    scan_result: Optional[ScanResult],
) -> AIAnalysisSnapshot:
    """Donanımı ve canlı Windows ayarlarını okuyarak profil bazlı gelişmiş AI optimizasyon planı üretir."""
    profile_key = normalize_profile_key(profile_name)
    profile_display = get_profile_display_name(profile_key)

    active_guid, active_power_name = _get_active_power_scheme()
    game_mode = _read_hkcu_dword(r"Software\Microsoft\GameBar", "AutoGameModeEnabled", default=1)
    game_dvr_enabled = _read_hkcu_dword(r"System\GameConfigStore", "GameDVR_Enabled", default=1)
    app_capture = _read_hkcu_dword(
        r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
        "AppCaptureEnabled",
        default=1,
    )
    transparency = _read_hkcu_dword(
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "EnableTransparency",
        default=1,
    )
    min_animate = _read_hkcu_str(r"Control Panel\Desktop\WindowMetrics", "MinAnimate", default="1")
    hags_val = _read_hklm_dword(
        r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
        "HwSchMode",
        default=None,
    )

    items: List[AIOptimizationItem] = []

    # 1) Windows Güç Planı Optimizasyonu
    if profile_key == PROFILE_GAMING:
        target_guid, target_label, action_kind = POWER_HIGH, L("Yüksek Performans", "High Performance"), "set_power_high"
        power_gain = L("+%5-10 İşlemci Tepki Hızı", "+5-10% CPU Responsiveness")
    elif profile_key == PROFILE_QUIET:
        target_guid, target_label, action_kind = POWER_SAVER, L("Güç Tasarrufu", "Power Saver"), "set_power_saver"
        power_gain = L("-%20 Boşta Güç & Fan Sesi", "-20% Idle Power & Fan Noise")
    else:
        target_guid, target_label, action_kind = POWER_BALANCED, L("Dengeli", "Balanced"), "set_power_balanced"
        power_gain = L("Dengeli CPU Boost & Verimlilik", "Balanced CPU Boost & Efficiency")

    power_ok = active_guid == target_guid
    items.append(
        AIOptimizationItem(
            opt_id="ai_power_plan",
            category=L("Güç & İşlemci", "Power & CPU"),
            title=L("Windows Güç Planı Profili", "Windows Power Plan Profile"),
            current_state=active_power_name,
            recommended_state=target_label,
            impact_gain=power_gain,
            impact_level="Yüksek",
            description=L(
                f"Seçili '{profile_display}' profili için işlemci frekans ve çekirdek park etme davranışını '{target_label}' planına geçirir.",
                f"Switches Windows CPU frequency scaling and core parking to '{target_label}' for '{profile_display}'.",
            ),
            already_optimal=power_ok,
            can_auto_apply=True,
            action_kind=action_kind,
        )
    )

    # 2) Donanıma Özel RAM Hızı / XMP-D.O.C.P AI Tespiti
    ram_mhz = _extract_ram_mhz(specs)
    is_ryzen = specs is not None and "ryzen" in specs.cpu_name.lower()
    if ram_mhz is not None and ram_mhz <= 2666:
        items.append(
            AIOptimizationItem(
                opt_id="ai_ram_xmp",
                category=L("Bellek & Donanım", "Memory & Hardware"),
                title=L("RAM Frekansı Düşük — BIOS XMP / D.O.C.P Önerisi", "Low RAM Speed — Enable BIOS XMP / D.O.C.P"),
                current_state=L(f"{ram_mhz} MHz (Temel JEDEC)", f"{ram_mhz} MHz (Base JEDEC)"),
                recommended_state="3000–3600 MHz (D.O.C.P / XMP)",
                impact_gain=L("+%8-15 CPU & Oyun FPS", "+8-15% CPU & Gaming FPS"),
                impact_level="Yüksek",
                description=L(
                    f"{'AMD Ryzen işlemcilerde Infinity Fabric doğrudan RAM frekansıyla ölçeklenir. ' if is_ryzen else ''}"
                    f"Belleğiniz şu an {ram_mhz} MHz hızında çalışıyor. BIOS > Ai Tweaker / D.O.C.P profilini açmak ciddi performans artışı sağlar.",
                    f"{'On AMD Ryzen CPUs, Infinity Fabric scales directly with RAM speed. ' if is_ryzen else ''}"
                    f"Your RAM is running at {ram_mhz} MHz. Enabling XMP / D.O.C.P in BIOS unlocks substantial performance gains.",
                ),
                already_optimal=False,
                can_auto_apply=False,
                action_kind="bios_xmp_info",
            )
        )

    # 3) Windows Oyun Modu (Game Mode)
    gm_enabled = game_mode == 1
    items.append(
        AIOptimizationItem(
            opt_id="ai_game_mode",
            category=L("Oyun & GPU", "Gaming & GPU"),
            title=L("Windows Oyun Modu (Arka Plan Kesintisi Engelleme)", "Windows Game Mode (Prevent Background Interrupts)"),
            current_state=L("Açık", "On") if gm_enabled else L("Kapalı", "Off"),
            recommended_state=L("Açık (Etkin)", "On (Enabled)"),
            impact_gain=L("Daha Stabil %1 Low FPS", "Smoother 1% Low FPS"),
            impact_level="Orta",
            description=L(
                "Oyun ve yoğun tam ekran uygulamalarda Windows Update bildirimlerini ve arka plan görev kesintilerini minimize ederek kare süresi dalgalanmalarını azaltır.",
                "Minimizes Windows Update notifications and background task interruptions during games and fullscreen apps for steadier frametimes.",
            ),
            already_optimal=gm_enabled,
            can_auto_apply=True,
            action_kind="enable_game_mode",
        )
    )

    # 3b) Xbox Game Bar / Game DVR Arka Plan Kaydı (Geri Alınabilir)
    dvr_off = (game_dvr_enabled == 0) and (app_capture == 0)
    want_dvr_off = profile_key in (PROFILE_GAMING, PROFILE_QUIET)
    items.append(
        AIOptimizationItem(
            opt_id="ai_game_dvr",
            category=L("Oyun & GPU", "Gaming & GPU"),
            title=L("Xbox Game DVR Arka Plan Video Kaydı", "Xbox Game DVR Background Recording"),
            current_state=L("Kapalı (Optimize)", "Off (Optimal)") if dvr_off else L("Açık (Arka Plan Kaydı)", "On (Background Capture)"),
            recommended_state=L("Kapalı (FPS & GPU Kazancı)", "Off (FPS & GPU Gain)") if want_dvr_off else L("Kapalı Önerilir", "Off Recommended"),
            impact_gain=L("+%5-12 CPU/GPU & Daha Akıcı Kare Süresi", "+5-12% CPU/GPU & Smoother Frametimes"),
            impact_level="Yüksek" if want_dvr_off else "Orta",
            description=L(
                "Xbox Game DVR açıkken arka planda sürekli video tamponlayarak CPU/GPU tüketir. Kapatıldığında tamamen geri alınabilir şekilde sistem yükünü düşürür.",
                "When enabled, Xbox Game DVR continuously buffers video in the background, consuming CPU/GPU. Disabling it is 100% reversible.",
            ),
            already_optimal=dvr_off,
            can_auto_apply=True,
            action_kind="disable_game_dvr",
        )
    )

    # 4) Görsel Efektler & Saydamlık (DWM Gecikme Optimizasyonu)
    want_fast_ui = profile_key in (PROFILE_GAMING, PROFILE_QUIET)
    ui_fast_now = (transparency == 0) and (min_animate == "0")
    if want_fast_ui:
        items.append(
            AIOptimizationItem(
                opt_id="ai_visual_fx",
                category=L("Arayüz & Tepki", "UI & Latency"),
                title=L("Masaüstü Saydamlık ve Pencere Animasyon Optimizasyonu", "Desktop Transparency & Window Animation Tuning"),
                current_state=L("Performans Modu", "Performance Mode") if ui_fast_now else L("Standart Efektler Açık", "Standard Effects On"),
                recommended_state=L("Saydamlık & Animasyon Kapalı", "Transparency & Animations Off"),
                impact_gain=L("Daha Akıcı Masaüstü & Düşük DWM Yükü", "Snappier Desktop & Lower DWM Load"),
                impact_level="Orta",
                description=L(
                    "Windows Acrylic saydamlık efektini ve pencere küçültme animasyonunu kapatarak DWM (Desktop Window Manager) GPU/RAM tüketimini azaltır.",
                    "Disables Windows Acrylic transparency and minimize animations to lower Desktop Window Manager (DWM) GPU/RAM overhead.",
                ),
                already_optimal=ui_fast_now,
                can_auto_apply=True,
                action_kind="optimize_visuals",
            )
        )
    else:
        ui_std_now = (transparency == 1) and (min_animate == "1")
        items.append(
            AIOptimizationItem(
                opt_id="ai_visual_fx",
                category=L("Arayüz & Tepki", "UI & Latency"),
                title=L("Masaüstü Görsel Efekt Dengesi", "Desktop Visual Effects Balance"),
                current_state=L("Standart Efektler Açık", "Standard Effects On") if ui_std_now else L("Performans Modu", "Performance Mode"),
                recommended_state=L("Akıcı Standart Efektler", "Smooth Standard Effects"),
                impact_gain=L("Konforlu Üretkenlik Arayüzü", "Comfortable Productivity UI"),
                impact_level="Düşük",
                description=L(
                    "Üretkenlik profili için modern Windows saydamlık ve pencere efektlerini açık tutar.",
                    "Keeps modern Windows transparency and smooth window effects enabled for productivity.",
                ),
                already_optimal=ui_std_now,
                can_auto_apply=True,
                action_kind="restore_visuals",
            )
        )

    # 5) GPU Donanım Hızlandırmalı Zamanlama (HAGS)
    hags_on = hags_val == 2
    gpu_label = specs.gpu_name if specs else L("Ekran Kartı", "Graphics Card")
    items.append(
        AIOptimizationItem(
            opt_id="ai_gpu_hags",
            category=L("Oyun & GPU", "Gaming & GPU"),
            title=L(f"GPU Donanım Hızlandırmalı Zamanlama ({gpu_label[:26]})", f"Hardware-Accelerated GPU Scheduling ({gpu_label[:24]})"),
            current_state=L("Etkin (HAGS=2)", "Enabled (HAGS=2)") if hags_on else L("Kapalı / Varsayılan", "Off / Default"),
            recommended_state=L("Etkin (Windows Grafik Ayarları)", "Enabled (Windows Graphics Settings)"),
            impact_gain=L("Düşük Giriş Gecikmesi (Latency)", "Lower Input Latency"),
            impact_level="Orta",
            description=L(
                "GPU bellek zamanlamasını işlemciden ekran kartına aktararak CPU darboğazını azaltır. Windows Grafik Ayarları ekranını doğrudan açabilirsiniz.",
                "Offloads GPU memory scheduling from the CPU to the graphics card to reduce latency. Opens Windows Graphics Settings directly.",
            ),
            already_optimal=hags_on,
            can_auto_apply=False,
            action_kind="open_graphics",
        )
    )

    # 6) Ağ & DNS Önbelleği Yenileme (kalıcı kayıtlı)
    saved = load_settings()
    now_ts = time.time()
    dns_flushed = (now_ts - float(saved.get("dns_flushed_at", 0.0))) < _OPT_VALIDITY_SEC
    temp_cleaned_recent = (now_ts - float(saved.get("temp_cleaned_at", 0.0))) < _OPT_VALIDITY_SEC
    temp_summary = str(saved.get("temp_summary", ""))
    startup_reviewed = bool(saved.get("startup_reviewed", False))

    items.append(
        AIOptimizationItem(
            opt_id="ai_flush_dns",
            category=L("Ağ & Gecikme", "Network & Latency"),
            title=L("DNS Çözümleyici Önbelleğini Yenile", "Flush DNS Resolver Cache"),
            current_state=L("Temizlendi (Kayıtlı)", "Flushed (Saved)") if dns_flushed else L("Eski DNS kayıtları birikebilir", "Stale DNS entries may accumulate"),
            recommended_state=L("Temiz DNS Önbelleği", "Clean DNS Cache"),
            impact_gain=L("Daha Hızlı Alan Adı Çözümleme", "Faster Domain Resolution"),
            impact_level="Düşük",
            description=L(
                "`ipconfig /flushdns` ile eski ve bozuk ağ yönlendirme kayıtlarını temizleyerek tarayıcı ve oyun sunucusu bağlantı gecikmelerini iyileştirir.",
                "Runs `ipconfig /flushdns` to clear stale routing records and improve browser and game server connection response.",
            ),
            already_optimal=dns_flushed,
            can_auto_apply=True,
            action_kind="flush_dns",
        )
    )

    # 7) Geçici Dosya & Önbellek Temizliği (Tarama sonucuna + kalıcı kayda göre)
    junk_bytes = scan_result.total_junk_bytes if scan_result else 0
    junk_files = scan_result.total_junk_files if scan_result else 0
    temp_still_clean = temp_cleaned_recent and junk_bytes < 500 * 1024 * 1024
    junk_ok = temp_still_clean or (junk_bytes < 150 * 1024 * 1024)
    if temp_still_clean:
        temp_cur_state = L(
            f"Temizlendi ({temp_summary})" if temp_summary else "Temizlendi (kilitli dosyalar korundu)",
            f"Cleaned ({temp_summary})" if temp_summary else "Cleaned (locked files preserved)",
        )
    elif scan_result:
        temp_cur_state = L(f"{format_bytes(junk_bytes)} ({junk_files:,} dosya)", f"{format_bytes(junk_bytes)} ({junk_files:,} files)")
    else:
        temp_cur_state = L("Tarama bekleniyor", "Awaiting scan")

    items.append(
        AIOptimizationItem(
            opt_id="ai_temp_clean",
            category=L("Depolama & Açılış", "Storage & Boot"),
            title=L("Geçici Dosya & Uygulama Önbelleği Temizliği", "Temporary Files & App Cache Cleanup"),
            current_state=temp_cur_state,
            recommended_state=L("< 150 MB Temiz Önbellek", "< 150 MB Clean Cache"),
            impact_gain=L(f"+{format_bytes(junk_bytes)} Boş SSD Alanı", f"+{format_bytes(junk_bytes)} Free SSD Space") if (junk_bytes and not temp_still_clean) else L("Temiz Disk", "Clean Disk"),
            impact_level="Yüksek" if (junk_bytes >= 500 * 1024 * 1024 and not temp_still_clean) else "Orta",
            description=L(
                "%TEMP%, tarayıcı ve geliştirici önbelleklerindeki kilitli olmayan dosyaları güvenle temizleyerek SSD boş alanını ve dosya sistemi tepkisini artırır.",
                "Safely removes unlocked files from %TEMP%, browser, and developer caches to reclaim SSD space and responsiveness.",
            ),
            already_optimal=junk_ok,
            can_auto_apply=True,
            action_kind="clean_temp",
        )
    )

    # 8) Başlangıç Uygulamaları Optimizasyonu
    startup_cnt = len(scan_result.startup_items) if scan_result else 0
    startup_ok = startup_reviewed or (startup_cnt <= 6)
    items.append(
        AIOptimizationItem(
            opt_id="ai_startup",
            category=L("Depolama & Açılış", "Storage & Boot"),
            title=L("Başlangıç Uygulamalarını Sadeleştir", "Streamline Startup Applications"),
            current_state=(
                L(f"{startup_cnt} Kayıt (İncelendi • Kayıtlı)", f"{startup_cnt} Items (Reviewed • Saved)")
                if startup_reviewed
                else (L(f"{startup_cnt} Başlangıç Kaydı", f"{startup_cnt} Startup Items") if scan_result else L("Kontrol ediliyor", "Checking"))
            ),
            recommended_state=L("<= 6 Temel Uygulama", "<= 6 Essential Apps"),
            impact_gain=L("~6-10 sn Daha Hızlı Açılış", "~6-10s Faster Boot Time"),
            impact_level="Orta" if not startup_ok else "Düşük",
            description=L(
                "Windows açılışında gereksiz çalışan uygulamaları kapatmak hem açılış süresini kısaltır hem de arka planda boşa harcanan RAM tüketimini düşürür.",
                "Disabling unnecessary startup apps shortens boot time and frees background RAM.",
            ),
            already_optimal=startup_ok,
            can_auto_apply=False,
            action_kind="open_startup",
        )
    )

    # Skor hesapla
    optimal_count = sum(1 for it in items if it.already_optimal)
    base_score = int((optimal_count / max(1, len(items))) * 100)
    current_score = max(35, min(98, base_score))
    auto_fixable = sum(1 for it in items if not it.already_optimal and it.can_auto_apply)
    potential_score = min(98, current_score + auto_fixable * 10 + (8 if not power_ok else 0))
    if potential_score < current_score:
        potential_score = current_score

    if specs is not None:
        hw_summary = f"{specs.cpu_name.split('(')[0].strip()}  •  {specs.gpu_name}  •  {specs.ram_total}"
    else:
        hw_summary = L("Donanım profili okunuyor...", "Reading hardware profile...")

    return AIAnalysisSnapshot(
        profile_name=profile_key,
        current_score=current_score,
        potential_score=potential_score,
        hardware_summary=hw_summary,
        items=tuple(items),
    )


@dataclass(frozen=True)
class OptimizationDryRunChange:
    key: str
    category: str
    name: str
    current_value: str
    target_value: str
    already_optimal: bool
    status_label: str
    reversible: bool
    detail: str = ""


@dataclass(frozen=True)
class OptimizationDryRunPreview:
    opt_id: str
    title: str
    profile_name: str
    items: Tuple[OptimizationDryRunChange, ...]
    will_change_count: int
    already_optimal_count: int
    total_checks: int
    estimated_cache_bytes: int
    estimated_cache_human: str
    estimated_cache_files: int
    reversible: bool
    reversibility_summary: str


def preview_optimization_changes(
    opt_id: Optional[str] = None,
    profile_name: str = PROFILE_BALANCED,
    specs: Optional[SystemSpecs] = None,
    scan_result: Optional[ScanResult] = None,
    item: Optional[AIOptimizationItem] = None,
) -> OptimizationDryRunPreview:
    """AI optimizasyon öğeleri uygulanmadan önce sistemi HİÇ değiştirmeden Dry-Run önizlemesi üretir."""
    profile_key = normalize_profile_key(profile_name)
    profile_display = get_profile_display_name(profile_key)

    if item is not None:
        targets = [item]
    else:
        snap = analyze_ai_optimizations(profile_key, specs, scan_result)
        if opt_id:
            targets = [it for it in snap.items if it.opt_id == opt_id]
        else:
            targets = list(snap.items)

    # Canlı kayıt defteri değerlerini salt okunur okuyarak kesin Mevcut → Yeni bilgisi sun
    cur_gm = _read_hkcu_dword(r"Software\Microsoft\GameBar", "AutoGameModeEnabled", default=1)
    cur_dvr = _read_hkcu_dword(r"System\GameConfigStore", "GameDVR_Enabled", default=1)
    cur_cap = _read_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", default=1)
    cur_trans = _read_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "EnableTransparency", default=1)
    cur_anim = _read_hkcu_str(r"Control Panel\Desktop\WindowMetrics", "MinAnimate", default="1")

    est_bytes = 0
    est_files = 0
    if scan_result is not None and scan_result.junk_categories:
        est_bytes = sum(max(0, int(c.total_bytes)) for c in scan_result.junk_categories)
        est_files = sum(max(0, int(c.file_count)) for c in scan_result.junk_categories)

    preview_items: List[OptimizationDryRunChange] = []
    for it in targets:
        cur_val = it.current_state
        tgt_val = it.recommended_state
        rev = True
        detail = it.description

        if it.action_kind == "enable_game_mode":
            cur_val = f"AutoGameModeEnabled: {cur_gm}"
            tgt_val = "AutoGameModeEnabled: 1"
        elif it.action_kind == "disable_game_dvr":
            cur_val = f"GameDVR_Enabled: {cur_dvr} • AppCapture: {cur_cap}"
            tgt_val = "GameDVR_Enabled: 0 • AppCapture: 0"
        elif it.action_kind == "restore_game_dvr":
            cur_val = f"GameDVR_Enabled: {cur_dvr} • AppCapture: {cur_cap}"
            tgt_val = "GameDVR_Enabled: 1 • AppCapture: 1"
        elif it.action_kind == "optimize_visuals":
            cur_val = f"Transparency: {cur_trans} • MinAnimate: {cur_anim}"
            tgt_val = "Transparency: 0 • MinAnimate: 0"
        elif it.action_kind == "restore_visuals":
            cur_val = f"Transparency: {cur_trans} • MinAnimate: {cur_anim}"
            tgt_val = "Transparency: 1 • MinAnimate: 1"
        elif it.action_kind == "clean_temp":
            rev = False
            detail = L(
                f"Tahmini {format_bytes(est_bytes)} ({est_files:,} geçici dosya) temizlenecek. Geri alınabilir kasa için Kapsül veya C: Disk Temizleme kullanın.",
                f"Estimated {format_bytes(est_bytes)} ({est_files:,} temp files) will be cleaned.",
            )
        elif not it.can_auto_apply:
            rev = True
            detail = L("Otomatik değişiklik yapmaz; ilgili Windows/BIOS rehberini açar.", "Read-only guide; opens relevant Windows/BIOS setting.")

        if it.already_optimal:
            st_lbl = L("Zaten Optimize", "Already Optimized")
        elif not it.can_auto_apply:
            st_lbl = L("Manuel Rehber", "Manual Guide")
        else:
            st_lbl = L("Değiştirilecek", "Will Change")

        preview_items.append(
            OptimizationDryRunChange(
                key=it.opt_id,
                category=it.category,
                name=it.title,
                current_value=cur_val,
                target_value=tgt_val,
                already_optimal=it.already_optimal,
                status_label=st_lbl,
                reversible=rev,
                detail=detail,
            )
        )

    will_change = sum(1 for x in preview_items if not x.already_optimal)
    already_opt = sum(1 for x in preview_items if x.already_optimal)
    all_rev = all(x.reversible for x in preview_items) if preview_items else True
    title = (
        targets[0].title
        if len(targets) == 1
        else L(f"AI İnce Ayarları ({profile_display})", f"AI Fine Tuning ({profile_display})")
    )
    rev_summary = (
        L("Tüm ayar değişiklikleri öncesi otomatik Snapshot yedeği alınır (1 tıkla geri alınabilir).", "Automatic Snapshot backup is saved before changes (1-click reversible).")
        if all_rev
        else L("Kayıt defteri ve güç ayarları Snapshot ile geri alınabilir; geçici dosyalar temizlenir.", "Registry & power tweaks are snapshot-reversible; temp files are cleaned.")
    )
    return OptimizationDryRunPreview(
        opt_id=opt_id or "all",
        title=title,
        profile_name=profile_display,
        items=tuple(preview_items),
        will_change_count=will_change,
        already_optimal_count=already_opt,
        total_checks=len(preview_items),
        estimated_cache_bytes=est_bytes,
        estimated_cache_human=format_bytes(est_bytes),
        estimated_cache_files=est_files,
        reversible=all_rev,
        reversibility_summary=rev_summary,
    )


def apply_ai_optimization(
    item: AIOptimizationItem,
    scan_result: Optional[ScanResult],
) -> Tuple[bool, str]:
    """Seçili AI optimizasyonunu güvenli şekilde Windows'ta uygular, hataları loglar ve kalıcı kaydeder."""
    kind = item.action_kind
    try:
        if kind == "set_power_high":
            ok, err = set_active_power_scheme(POWER_HIGH)
            if not ok:
                return False, err
            return True, L("Güç planı 'Yüksek Performans' olarak ayarlandı.", "Power plan set to 'High Performance'.")

        if kind == "set_power_balanced":
            ok, err = set_active_power_scheme(POWER_BALANCED)
            if not ok:
                return False, err
            return True, L("Güç planı 'Dengeli' olarak ayarlandı.", "Power plan set to 'Balanced'.")

        if kind == "set_power_saver":
            ok, err = set_active_power_scheme(POWER_SAVER)
            if not ok:
                return False, err
            return True, L("Güç planı 'Güç Tasarrufu' olarak ayarlandı.", "Power plan set to 'Power Saver'.")

        if kind == "enable_game_mode":
            ok, err = _write_hkcu_dword(r"Software\Microsoft\GameBar", "AutoGameModeEnabled", 1)
            if not ok:
                return False, L(f"Oyun Modu yazılamadı: {err}", f"Failed to enable Game Mode: {err}")
            return True, L("Windows Oyun Modu etkinleştirildi.", "Windows Game Mode enabled.")

        if kind == "disable_game_dvr":
            ok1, err1 = _write_hkcu_dword(r"System\GameConfigStore", "GameDVR_Enabled", 0)
            ok2, err2 = _write_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
                "AppCaptureEnabled",
                0,
            )
            if not (ok1 and ok2):
                err = "; ".join(e for e in (err1, err2) if e)
                return False, L(f"Game DVR kapatılamadı: {err}", f"Failed to disable Game DVR: {err}")
            return True, L("Xbox Game DVR arka plan kaydı kapatıldı (geri alınabilir).", "Xbox Game DVR background capture disabled (reversible).")

        if kind == "restore_game_dvr":
            ok1, err1 = _write_hkcu_dword(r"System\GameConfigStore", "GameDVR_Enabled", 1)
            ok2, err2 = _write_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
                "AppCaptureEnabled",
                1,
            )
            if not (ok1 and ok2):
                err = "; ".join(e for e in (err1, err2) if e)
                return False, L(f"Game DVR geri yüklenemedi: {err}", f"Failed to restore Game DVR: {err}")
            return True, L("Xbox Game DVR varsayılan ayarına geri yüklendi.", "Xbox Game DVR restored to default.")

        if kind == "optimize_visuals":
            ok1, err1 = _write_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "EnableTransparency",
                0,
            )
            ok2, err2 = _write_hkcu_str(r"Control Panel\Desktop\WindowMetrics", "MinAnimate", "0")
            if not (ok1 and ok2):
                err = "; ".join(e for e in (err1, err2) if e)
                return False, L(f"Görsel efektler güncellenemedi: {err}", f"Failed to update visual effects: {err}")
            return True, L("Saydamlık ve pencere animasyonları performans moduna alındı.", "Transparency and animations set to performance mode.")

        if kind == "restore_visuals":
            ok1, err1 = _write_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "EnableTransparency",
                1,
            )
            ok2, err2 = _write_hkcu_str(r"Control Panel\Desktop\WindowMetrics", "MinAnimate", "1")
            if not (ok1 and ok2):
                err = "; ".join(e for e in (err1, err2) if e)
                return False, L(f"Görsel efektler geri yüklenemedi: {err}", f"Failed to restore visual effects: {err}")
            return True, L("Standart Windows görsel efektleri geri yüklendi.", "Standard Windows visual effects restored.")

        if kind == "flush_dns":
            ok, _, err = run_hidden_command(["ipconfig", "/flushdns"], timeout=8.0)
            if not ok:
                return False, L(f"DNS önbelleği temizlenemedi: {err}", f"Failed to flush DNS cache: {err}")
            save_settings({"dns_flushed_at": time.time()})
            return True, L("DNS çözümleyici önbelleği başarıyla temizlendi.", "DNS resolver cache flushed successfully.")

        if kind == "clean_temp":
            if scan_result and scan_result.junk_categories:
                cats = scan_result.junk_categories
            else:
                cats = (JunkCategory("Kullanıcı Geçici (%TEMP%)", tempfile.gettempdir(), 0, 0),)
            deleted, freed = clean_temp_and_caches(cats)
            summary = f"{format_bytes(freed)} / {deleted:,} dosya"
            save_settings({"temp_cleaned_at": time.time(), "temp_summary": summary})
            return True, f"{format_bytes(freed)} geçici dosya temizlendi ({deleted:,} dosya)."

        if kind == "open_graphics":
            if sys.platform.startswith("win"):
                os.startfile("ms-settings:display-advancedgraphics")
            return True, "Windows Grafik Ayarları (HAGS) açıldı."

        if kind == "open_startup":
            if sys.platform.startswith("win"):
                os.startfile("ms-settings:startupapps")
            save_settings({"startup_reviewed": True})
            return True, "Windows Başlangıç Uygulamaları açıldı."

        if kind == "open_storage":
            if sys.platform.startswith("win"):
                os.startfile("ms-settings:storagesense")
            return True, "Windows Depolama Temizliği açıldı."

        if kind == "bios_xmp_info":
            return (
                True,
                "BIOS'a girip (Del/F2) Ai Tweaker > D.O.C.P / XMP profilini etkinleştirmeniz önerilir.",
            )

        return False, L("Bilinmeyen aksiyon.", "Unknown action.")
    except Exception as exc:
        _log.error("AI optimizasyonu uygulanamadı (%s): %s", kind, exc)
        return False, L(f"Uygulanamadı: {exc}", f"Failed to apply: {exc}")


# ======================================================================
# AKILLI DNS (SMART DNS) — DURUM, BENCHMARK, SNAPSHOT'LI UYGULA & GERİ AL
# ======================================================================
def _get_active_dns_snapshot_summary() -> Optional[Dict[str, Any]]:
    """Henüz geri alınmamış en güncel Smart DNS BackupSnapshot kaydını döndürür."""
    for snap in list_backup_snapshots():
        if snap.capsule_id == "smart_dns" and not snap.reverted:
            dns_b = snap.before_state.get("dns_backup") if isinstance(snap.before_state, dict) else None
            if isinstance(dns_b, dict):
                return {
                    "snapshot_id": snap.snapshot_id,
                    "created_at": snap.created_at,
                    "label": snap.label,
                    "adapter_name": str(dns_b.get("adapter_name", "")),
                    "is_dhcp": bool(dns_b.get("is_dhcp", True)),
                    "servers": list(dns_b.get("servers") or []),
                }
    return None


def get_smart_dns_status() -> Dict[str, Any]:
    """Aktif bağdaştırıcı, mevcut IPv4 DNS adresleri, aktif yedek ve sağlayıcı kataloğunu döndürür."""
    net = get_active_network_dns()
    active_snap = _get_active_dns_snapshot_summary()
    providers = [
        {
            "id": p["id"],
            "name": p["name"],
            "primary": p["primary"],
            "secondary": p["secondary"],
            "tagline": L(p["tag_tr"], p["tag_en"]),
            "accent": p["accent"],
        }
        for p in DNS_PROVIDERS
    ]
    return {
        **net,
        "active_snapshot": active_snap,
        "providers": providers,
    }


def run_smart_dns_benchmark() -> Dict[str, Any]:
    """Aktif bağdaştırıcının mevcut DNS'i dahil tüm sağlayıcılarda paralel gerçek UDP ms testi çalıştırır."""
    net = get_active_network_dns()
    cur_ip = net["servers"][0] if (net.get("ok") and net.get("servers")) else ""
    bench = benchmark_dns_providers(current_dns_ip=cur_ip)
    bench["network"] = net
    bench["active_snapshot"] = _get_active_dns_snapshot_summary()
    return bench


def apply_smart_dns_provider(
    provider_id: Optional[str] = None,
    primary: str = "",
    secondary: str = "",
    label: str = "",
) -> Tuple[bool, str, str, Dict[str, Any]]:
    """Seçilen veya belirtilen DNS'i aktif bağdaştırıcıya uygular; değişiklik öncesi BackupSnapshot kaydeder."""
    cur = get_active_network_dns()
    if not cur.get("ok") or not cur.get("adapter_name"):
        return False, cur.get("error") or L("Aktif ağ bağdaştırıcısı bulunamadı.", "Active network adapter not found."), "", get_smart_dns_status()

    servers: List[str] = []
    prov_label = label.strip()
    if provider_id:
        match = next((p for p in DNS_PROVIDERS if p["id"] == str(provider_id).strip().lower()), None)
        if match:
            servers = [match["primary"], match["secondary"]]
            prov_label = prov_label or match["name"]

    if not servers:
        for ip in (primary, secondary):
            s = str(ip or "").strip()
            if is_valid_ipv4(s) and s not in servers:
                servers.append(s)
        if not prov_label and servers:
            _, prov_label = identify_dns_provider(servers)

    if not servers:
        return False, L("Geçerli bir DNS sağlayıcısı veya IPv4 adresi seçilmedi.", "No valid DNS provider or IPv4 address selected."), "", get_smart_dns_status()

    adapter_name = str(cur["adapter_name"])
    old_servers = list(cur.get("servers") or [])
    was_dhcp = bool(cur.get("is_dhcp", True))
    old_desc = (
        L("Otomatik (DHCP)", "Automatic (DHCP)")
        if was_dhcp
        else (", ".join(old_servers) if old_servers else L("Özel", "Custom"))
    )

    before_state: Dict[str, Any] = {
        "dns_backup": {
            "adapter_name": adapter_name,
            "interface_index": int(cur.get("interface_index", 0) or 0),
            "is_dhcp": was_dhcp,
            "servers": old_servers,
            "provider_name": str(cur.get("provider_name", "")),
        }
    }
    snap = create_backup_snapshot(
        label=L(f"🌐 Akıllı DNS: {prov_label} ({adapter_name})", f"🌐 Smart DNS: {prov_label} ({adapter_name})"),
        capsule_id="smart_dns",
        before_state=before_state,
        changes_summary=[
            L(
                f"Bağdaştırıcı ({adapter_name}): {old_desc} → {prov_label} ({', '.join(servers)})",
                f"Adapter ({adapter_name}): {old_desc} → {prov_label} ({', '.join(servers)})",
            ),
            L("DNS Önbelleği → Yenilendi (ipconfig /flushdns)", "DNS Cache → Flushed (ipconfig /flushdns)"),
        ],
    )

    ok, msg = apply_windows_dns(adapter_name=adapter_name, servers=servers, set_auto=False)
    if not ok:
        # Uygulama başarısız/iptal olduysa boş yedek bırakma
        delete_backup_snapshot(snap.snapshot_id)
        return False, msg, "", get_smart_dns_status()

    save_settings(
        {
            "dns_flushed_at": time.time(),
            "smart_dns_last_snapshot_id": snap.snapshot_id,
            "smart_dns_active_provider": provider_id or prov_label,
        }
    )
    return True, msg, snap.snapshot_id, get_smart_dns_status()


def revert_smart_dns(snapshot_id: str = "", to_auto: bool = False) -> Tuple[bool, str, Dict[str, Any]]:
    """Önceki BackupSnapshot DNS ayarına veya Otomatik (DHCP) DNS'e tek tıkla geri döner."""
    if not to_auto:
        target_sid = str(snapshot_id or "").strip()
        if not target_sid:
            active_snap = _get_active_dns_snapshot_summary()
            if active_snap:
                target_sid = str(active_snap["snapshot_id"])
        if target_sid:
            ok, msg = restore_backup_snapshot(target_sid)
            if ok:
                save_settings({"dns_flushed_at": time.time(), "smart_dns_last_snapshot_id": ""})
            return ok, msg, get_smart_dns_status()

    # Doğrudan Otomatik (DHCP) DNS'e dön
    cur = get_active_network_dns()
    if not cur.get("ok") or not cur.get("adapter_name"):
        return False, cur.get("error") or L("Aktif ağ bağdaştırıcısı bulunamadı.", "Active network adapter not found."), get_smart_dns_status()
    ok, msg = apply_windows_dns(adapter_name=str(cur["adapter_name"]), set_auto=True)
    if ok:
        save_settings({"dns_flushed_at": time.time(), "smart_dns_active_provider": "dhcp"})
    return ok, msg, get_smart_dns_status()


def flush_dns_cache() -> Tuple[bool, str]:
    """Windows DNS çözümleyici önbelleğini konsol açmadan temizler."""
    if not sys.platform.startswith("win"):
        return False, L("DNS önbelleği temizleme yalnızca Windows'ta desteklenir.", "DNS flush is only supported on Windows.")
    ok, _, err = run_hidden_command(["ipconfig", "/flushdns"], timeout=8.0)
    if not ok:
        return False, L(f"DNS önbelleği temizlenemedi: {err}", f"Failed to flush DNS cache: {err}")
    save_settings({"dns_flushed_at": time.time()})
    return True, L("DNS çözümleyici önbelleği başarıyla temizlendi.", "DNS resolver cache flushed successfully.")
