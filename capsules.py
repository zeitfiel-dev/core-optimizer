from __future__ import annotations

import ctypes
import os
import re
import subprocess
import sys
import tempfile
import threading
import time
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any, Callable, Dict, List, Optional, Sequence, Tuple

import psutil

from backup_manager import (
    BackupSnapshot,
    capture_windows_settings_state,
    clean_disk_items_reversible,
    create_backup_snapshot,
    get_backup_snapshot,
    log_recycled_files,
    restore_backup_snapshot,
    update_snapshot_changes,
)
from i18n import L
from scanner import (
    DiagnosticFinding,
    DiskCleanupItem,
    DuplicateGroup,
    JunkCategory,
    ScanResult,
    analyze_downloads_lifecycle,
    capture_system_snapshot,
    format_bytes,
    scan_c_drive_cleanup_items,
    send_to_recycle_bin,
)
from sensors import apply_windows_cooling_policy
from settings_store import load_settings, save_settings
from win_system_helpers import (
    POWER_BALANCED,
    POWER_HIGH,
    get_logger,
    hidden_startupinfo,
    read_hkcu_dword,
    run_hidden_command,
    set_active_power_scheme,
    write_hkcu_dword as _write_hkcu_dword,
    write_hkcu_str as _write_hkcu_str,
)

if sys.platform.startswith("win"):
    import winreg
else:
    winreg = None  # type: ignore[assignment]

_log = get_logger("capsules")


CAPSULE_GAMING = "gaming"
CAPSULE_BALANCED = "balanced"
CAPSULE_EDITING = "editing"
CAPSULE_WORKSTATION = "workstation"
CAPSULE_CUSTOM = "custom"

AUTO_CAPSULE_MODE_AUTO = "auto"
AUTO_CAPSULE_MODE_SUGGEST = "suggest"

# Çalışan süreç (.exe) -> Kapsül eşleştirme haritası (öncelik: custom > gaming > editing > workstation)
DEFAULT_APP_CAPSULE_MAP: Dict[str, Tuple[str, ...]] = {
    CAPSULE_GAMING: (
        "cs2.exe",
        "csgo.exe",
        "valorant-win64-shipping.exe",
        "valorant.exe",
        "league of legends.exe",
        "dota2.exe",
        "fortniteclient-win64-shipping.exe",
        "r5apex.exe",
        "tslgame.exe",
        "gta5.exe",
        "cyberpunk2077.exe",
        "eldenring.exe",
        "overwatch.exe",
        "cod.exe",
        "modernwarfare.exe",
        "blackops6.exe",
        "rustclient.exe",
        "bg3.exe",
        "bg3_dx11.exe",
        "witcher3.exe",
        "rdr2.exe",
        "helldivers2.exe",
        "warframe.x64.exe",
        "destiny2.exe",
        "rocketleague.exe",
        "fc24.exe",
        "fc25.exe",
        "forzahorizon5.exe",
        "rainbowsix.exe",
        "escapefromtarkov.exe",
        "deadlock.exe",
        "marvel-win64-shipping.exe",
    ),
    CAPSULE_EDITING: (
        "resolve.exe",
        "davinci resolve.exe",
        "adobe premiere pro.exe",
        "afterfx.exe",
        "photoshop.exe",
        "blender.exe",
        "illustrator.exe",
        "indesign.exe",
        "lightroom.exe",
        "audition.exe",
        "cinema 4d.exe",
        "maya.exe",
        "3dsmax.exe",
        "houdini.exe",
        "unrealeditor.exe",
        "unity.exe",
        "obs64.exe",
        "capcut.exe",
    ),
    CAPSULE_WORKSTATION: (
        "code.exe",
        "pycharm64.exe",
        "idea64.exe",
        "webstorm64.exe",
        "clion64.exe",
        "rider64.exe",
        "devenv.exe",
        "studio64.exe",
        "cursor.exe",
        "windsurf.exe",
        "ollama.exe",
        "lm studio.exe",
        "docker desktop.exe",
    ),
}

_AUTO_CAPSULE_PRIORITY: Tuple[str, ...] = (
    CAPSULE_CUSTOM,
    CAPSULE_GAMING,
    CAPSULE_EDITING,
    CAPSULE_WORKSTATION,
)


def _normalize_proc_token(name: str) -> str:
    raw = str(name or "").strip().lower()
    if not raw:
        return ""
    # "DaVinci Resolve (Resolve.exe)" biçimindeki etiketlerden .exe adını çıkar
    m = re.search(r"\(([^()]+\.exe)\)", raw)
    if m:
        raw = m.group(1).strip().lower()
    return Path(raw).name


def match_process_to_capsule(
    process_name: str,
    custom_apps: Optional[Sequence[str]] = None,
    extra_map: Optional[Dict[str, Sequence[str]]] = None,
) -> Optional[str]:
    """Tek bir süreç adını (.exe) öncelik sırasına göre en uygun kapsül kimliğine eşler."""
    proc = _normalize_proc_token(process_name)
    if not proc:
        return None
    proc_stem = Path(proc).stem

    # 1) Kullanıcının Özel Uygulama listesi en yüksek önceliğe sahiptir
    for tok in (custom_apps or ()):
        c_tok = _normalize_proc_token(tok)
        if not c_tok:
            continue
        c_stem = Path(c_tok).stem
        if proc == c_tok or proc_stem == c_stem:
            return CAPSULE_CUSTOM

    # 2) Ek kullanıcı haritası + yerleşik oyun/kurgu/iş istasyonu haritası
    for cid in (CAPSULE_GAMING, CAPSULE_EDITING, CAPSULE_WORKSTATION):
        extra_entries = (extra_map or {}).get(cid, ())
        for entry in extra_entries:
            e_tok = _normalize_proc_token(entry)
            if e_tok and (proc == e_tok or proc_stem == Path(e_tok).stem):
                return cid
        if proc in DEFAULT_APP_CAPSULE_MAP.get(cid, ()):
            return cid
    return None


def detect_active_capsule_trigger(
    running_processes: Optional[Sequence[str]] = None,
    custom_apps: Optional[Sequence[str]] = None,
    extra_map: Optional[Dict[str, Sequence[str]]] = None,
) -> Optional[Tuple[str, str]]:
    """Çalışan süreçler içinde en yüksek öncelikli eşleşen (capsule_id, exe_name) çiftini bulur."""
    if running_processes is None:
        names: List[str] = []
        try:
            for p in psutil.process_iter(["name"]):
                try:
                    nm = str(p.info.get("name") or "").strip()
                    if nm:
                        names.append(nm)
                except (psutil.NoSuchProcess, psutil.AccessDenied, psutil.ZombieProcess):
                    continue
        except Exception as exc:
            _log.debug("Çalışan süreç taraması atlandı: %s", exc)
            return None
    else:
        names = [str(n).strip() for n in running_processes if str(n).strip()]

    best_rank = len(_AUTO_CAPSULE_PRIORITY) + 1
    best_match: Optional[Tuple[str, str]] = None
    for proc_name in names:
        cid = match_process_to_capsule(proc_name, custom_apps=custom_apps, extra_map=extra_map)
        if cid is None:
            continue
        rank = _AUTO_CAPSULE_PRIORITY.index(cid)
        if rank < best_rank:
            best_rank = rank
            best_match = (cid, _normalize_proc_token(proc_name))
            if rank == 0:
                break
    return best_match


@dataclass(frozen=True)
class CapsuleSpec:
    capsule_id: str
    icon: str
    title: str
    subtitle: str
    accent_color: str
    highlights: Tuple[str, ...]
    badge: str


@dataclass(frozen=True)
class CapsuleRunResult:
    capsule_id: str
    ok: bool
    summary: str
    changes: Tuple[str, ...]
    snapshot: BackupSnapshot
    before_metrics: Dict[str, float]
    after_metrics: Dict[str, float]
    after_state: Dict[str, Any] = field(default_factory=dict)


@dataclass(frozen=True)
class DryRunSettingChange:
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
class CapsuleDryRunPreview:
    capsule_id: str
    capsule_title: str
    capsule_icon: str
    items: Tuple[DryRunSettingChange, ...]
    will_change_count: int
    already_optimal_count: int
    total_checks: int
    estimated_cache_bytes: int
    estimated_cache_human: str
    estimated_cache_files: int
    reversible: bool
    reversibility_summary: str
    custom_apps: Tuple[str, ...] = ()
    matching_running_apps: int = 0


@dataclass(frozen=True)
class CapsuleDeltaReport:
    capsule_id: str
    capsule_title: str
    snapshot_id: str
    reversible: bool
    cleanup_batch_id: str
    ram_before_mb: float
    ram_after_mb: float
    ram_delta_mb: float
    ram_delta_text: str
    disk_before_gb: float
    disk_after_gb: float
    disk_delta_mb: float
    disk_delta_text: str
    cache_freed_mb: float
    process_before: int
    process_after: int
    process_delta: int
    service_before: int
    service_after: int
    service_delta: int
    changed_settings_count: int
    already_optimal_count: int
    changed_settings: Tuple[Dict[str, str], ...]
    summary_actions: Tuple[str, ...]


@dataclass(frozen=True)
class QuickCheckCategory:
    cat_id: str
    icon: str
    title: str
    status_text: str
    detail_text: str
    severity: str  # "clean" | "warn" | "info"
    can_auto_fix: bool
    target_section: str


@dataclass(frozen=True)
class DuplicateSafetyAdvice:
    risk_level: str  # "safe" | "caution"
    badge_text: str
    why_duplicate: str
    safe_recommendation: str
    default_selected: bool


def get_capsule_specs(custom_apps: Optional[Sequence[str]] = None) -> List[CapsuleSpec]:
    apps = list(custom_apps or [])
    custom_sub = (
        L(
            f"Seçili uygulamalar: {', '.join(apps[:3])}{'...' if len(apps) > 3 else ''}",
            f"Selected apps: {', '.join(apps[:3])}{'...' if len(apps) > 3 else ''}",
        )
        if apps
        else L(
            "Kendi seçtiğin uygulamalar için özel öncelik & performans kapsülü",
            "Build a tailored priority & performance capsule for your chosen apps",
        )
    )
    return [
        CapsuleSpec(
            capsule_id=CAPSULE_GAMING,
            icon="🎮",
            title=L("Oyun Kapsülü", "Optimize for Gaming"),
            subtitle=L("Maksimum FPS, düşük gecikme ve sıfır arka plan kesintisi", "Max FPS, low input latency & zero background interrupts"),
            accent_color="#818CF8",
            highlights=(
                L("• Yüksek Performans güç planı & Aktif Soğutma", "• High Performance power plan & Active Cooling"),
                L("• Windows Oyun Modu AÇIK + Xbox Game DVR KAPALI", "• Windows Game Mode ON + Xbox Game DVR OFF"),
                L("• Düşük DWM gecikmesi + DNS & önbellek temizliği", "• Low DWM latency + DNS & cache cleanup"),
            ),
            badge=L("FPS & Gecikme", "FPS & Latency"),
        ),
        CapsuleSpec(
            capsule_id=CAPSULE_BALANCED,
            icon="🌿",
            title=L("Dengeli / Günlük Kullanım", "Balanced / Daily Use"),
            subtitle=L(
                "Tarayıcı, film/dizi izleme, sosyal medya ve sessiz günlük akış için ideal",
                "Ideal for web browsing, movies/streaming, social media & quiet daily use",
            ),
            accent_color="#4ADE80",
            highlights=(
                L("• Dengeli güç planı & sessiz/serin fan politikası", "• Balanced power plan & whisper-quiet cooling policy"),
                L("• Akıcı tarayıcı & video akışı (Game DVR kapalı, net arayüz)", "• Smooth browser & video playback (Game DVR off, crisp UI)"),
                L("• Hızlı sayfa yükleme için DNS yenileme + güvenli önbellek temizliği", "• DNS flush for snappy browsing + safe temp cache cleanup"),
            ),
            badge=L("Günlük & Medya", "Daily & Media"),
        ),
        CapsuleSpec(
            capsule_id=CAPSULE_EDITING,
            icon="🎬",
            title=L("Kurgu & Tasarım", "Optimize for Editing"),
            subtitle=L("Premiere, DaVinci, After Effects, Blender & Photoshop için kararlı hız", "Steady throughput for Premiere, DaVinci, Blender & Photoshop"),
            accent_color="#38BDF8",
            highlights=(
                L("• Yüksek Performans güç + GPU NVENC için Game DVR KAPALI", "• High Performance power + Game DVR OFF to free NVENC"),
                L("• Medya / geçici önbellek temizliği (projelere dokunmaz)", "• Safe media/temp cache cleanup (projects untouched)"),
                L("• Görsel netlik korunur + Aktif termal soğutma", "• Clean UI preserved + Active thermal cooling"),
            ),
            badge=L("Render & RAM", "Render & RAM"),
        ),
        CapsuleSpec(
            capsule_id=CAPSULE_WORKSTATION,
            icon="💻",
            title=L("İş İstasyonu", "Optimize for Workstation"),
            subtitle=L("Yazılım geliştirme, yerel AI ve çoklu görev için dengeli verimlilik", "Balanced efficiency for coding, local AI & heavy multitasking"),
            accent_color="#22C55E",
            highlights=(
                L("• Dengeli güç planı & akıcı standart masaüstü efektleri", "• Balanced power plan & smooth standard UI effects"),
                L("• DNS yenileme + geçici önbellek temizliği", "• DNS flush + safe temporary cache cleanup"),
                L("• Geliştirici diskleri (Ollama/HF/WSL2/npm) korunur", "• Dev caches (Ollama/HF/WSL2/npm) safely preserved"),
            ),
            badge=L("Kod & AI", "Dev & AI"),
        ),
        CapsuleSpec(
            capsule_id=CAPSULE_CUSTOM,
            icon="🧩",
            title=L("Özel Uygulamalar", "Optimize for Custom Apps"),
            subtitle=custom_sub,
            accent_color="#F59E0B",
            highlights=(
                L("• Seçtiğin uygulamalara canlı Yüksek CPU Önceliği verir", "• Boosts live CPU priority for your chosen apps"),
                L("• Yüksek Performans güç planı + Game DVR KAPALI", "• High Performance power + Game DVR OFF"),
                L("• %100 geri alınabilir otomatik Snapshot yedeği", "• 100% reversible automatic Snapshot backup"),
            ),
            badge=L(f"{len(apps)} Uygulama", f"{len(apps)} Apps") if apps else L("Özelleştir", "Customize"),
        ),
    ]


_COMMON_APP_SUGGESTIONS = [
    ("DaVinci Resolve", "Resolve.exe"),
    ("Adobe Premiere Pro", "Adobe Premiere Pro.exe"),
    ("Adobe After Effects", "AfterFX.exe"),
    ("Adobe Photoshop", "Photoshop.exe"),
    ("Blender", "blender.exe"),
    ("OBS Studio", "obs64.exe"),
    ("Visual Studio Code", "Code.exe"),
    ("Google Chrome", "chrome.exe"),
    ("Discord", "Discord.exe"),
    ("Valorant", "VALORANT-Win64-Shipping.exe"),
    ("CS2", "cs2.exe"),
    ("League of Legends", "League of Legends.exe"),
]

_SYSTEM_PROCS_IGNORE = {
    "svchost.exe", "system", "registry", "idle", "csrss.exe", "wininit.exe",
    "winlogon.exe", "services.exe", "lsass.exe", "dwm.exe", "explorer.exe",
    "conhost.exe", "runtimebroker.exe", "searchhost.exe", "taskhostw.exe",
    "sihost.exe", "ctfmon.exe", "fontdrvhost.exe", "smss.exe", "spoolsv.exe",
    "memory compression", "system idle process", "audiodg.exe", "dllhost.exe",
    "shellexperiencehost.exe", "startmenuexperiencehost.exe", "textinputhost.exe",
    "applicationframehost.exe", "securityhealthservice.exe", "msmpeng.exe",
}


def discover_user_apps(limit: int = 24) -> List[Tuple[str, str]]:
    """Özel kapsül seçicisi için aktif çalışan kullanıcı uygulamalarını + popüler araçları listeler."""
    found: Dict[str, str] = {}
    for label, exe in _COMMON_APP_SUGGESTIONS:
        found[exe.lower()] = label

    try:
        for proc in psutil.process_iter(["name", "memory_info"]):
            try:
                name = str(proc.info.get("name") or "").strip()
                if not name or name.lower() in _SYSTEM_PROCS_IGNORE:
                    continue
                if name.lower().endswith(".exe") and name.lower() not in found:
                    mem = proc.info.get("memory_info")
                    if mem and mem.rss >= 40 * 1024 * 1024:
                        pretty = Path(name).stem
                        found[name.lower()] = f"{pretty} ({name})"
            except (psutil.NoSuchProcess, psutil.AccessDenied, psutil.ZombieProcess):
                continue
    except Exception:
        pass

    items = [(label, exe) for exe, label in found.items()]
    return items[:limit]


def _set_power_plan(guid: str) -> Tuple[bool, str]:
    return set_active_power_scheme(guid)


def _flush_dns() -> Tuple[bool, str]:
    if not sys.platform.startswith("win"):
        return False, L("DNS yenileme yalnızca Windows'ta desteklenir.", "DNS flush is only supported on Windows.")
    ok, _, err = run_hidden_command(["ipconfig", "/flushdns"], timeout=8.0)
    if ok:
        save_settings({"dns_flushed_at": time.time()})
        return True, ""
    _log.warning("DNS önbelleği yenilenemedi: %s", err)
    return False, err


def _build_reversible_temp_items(scan_result: Optional[ScanResult]) -> List[DiskCleanupItem]:
    """Kapsül ve Hızlı Bakım geçici önbelleklerini geri alınabilir DiskCleanupItem listesine dönüştürür."""
    cats = (
        list(scan_result.junk_categories)
        if (scan_result and scan_result.junk_categories)
        else [JunkCategory("Temp (%TEMP%)", tempfile.gettempdir(), 0, 0)]
    )
    items: List[DiskCleanupItem] = []
    seen_paths: set[str] = set()
    for idx, cat in enumerate(cats):
        raw_path = str(cat.path or "").strip()
        if not raw_path:
            continue
        norm = os.path.normcase(os.path.abspath(raw_path))
        if norm in seen_paths or not os.path.isdir(raw_path):
            continue
        seen_paths.add(norm)
        items.append(
            DiskCleanupItem(
                item_id=f"capsule_temp_{idx}",
                category=L("Kapsül Önbellek", "Capsule Cache"),
                name=cat.name,
                description=L("Kapsül çalışırken geri alınabilir kasaya taşınan geçici dosyalar", "Temporary files moved to reversible vault during capsule run"),
                path=raw_path,
                total_bytes=int(cat.total_bytes),
                file_count=int(cat.file_count),
                is_file_target=False,
                is_cookie=False,
                default_selected=True,
                glob_pattern="",
            )
        )
    return items


def _apply_reg_writes(writes: Sequence[Tuple[bool, str]], label: str, changes: List[str], warnings: List[str]) -> None:
    errs = [err for ok, err in writes if not ok and err]
    if errs:
        warnings.append(f"{label}: {errs[0]}")
        _log.warning("Kapsül ayarı kısmen uygulanamadı (%s): %s", label, "; ".join(errs))
    else:
        changes.append(label)


def _boost_selected_processes(app_tokens: Sequence[str]) -> int:
    """Seçilen uygulamaların şu an çalışan süreçlerine güvenli ABOVE_NORMAL öncelik verir."""
    if not app_tokens or not sys.platform.startswith("win"):
        return 0
    tokens = [t.strip().lower() for t in app_tokens if t.strip()]
    boosted = 0
    for proc in psutil.process_iter(["name"]):
        try:
            pname = str(proc.info.get("name") or "").lower()
            stem = Path(pname).stem
            if any(tok in pname or tok in stem or pname in tok for tok in tokens):
                proc.nice(psutil.ABOVE_NORMAL_PRIORITY_CLASS)
                boosted += 1
        except (psutil.NoSuchProcess, psutil.AccessDenied, psutil.ZombieProcess, OSError):
            continue
    return boosted


def run_capsule(
    capsule_id: str,
    scan_result: Optional[ScanResult],
    custom_apps: Optional[Sequence[str]] = None,
    *,
    trigger_app: str = "",
    is_auto_trigger: bool = False,
) -> CapsuleRunResult:
    """Seçili kullanım kapsülünü önce otomatik Snapshot yedeği alarak güvenle uygular."""
    labels = {
        CAPSULE_GAMING: L("🎮 Oyun Kapsülü", "🎮 Gaming Capsule"),
        CAPSULE_BALANCED: L("🌿 Dengeli / Günlük Kullanım Kapsülü", "🌿 Balanced / Daily Use Capsule"),
        CAPSULE_EDITING: L("🎬 Kurgu & Tasarım Kapsülü", "🎬 Editing Capsule"),
        CAPSULE_WORKSTATION: L("💻 İş İstasyonu Kapsülü", "💻 Workstation Capsule"),
        CAPSULE_CUSTOM: L("🧩 Özel Uygulama Kapsülü", "🧩 Custom Apps Capsule"),
    }
    cap_label = labels.get(capsule_id, capsule_id)
    snap_label = (
        L(f"🤖 Oto: {cap_label} ({trigger_app})", f"🤖 Auto: {cap_label} ({trigger_app})")
        if (is_auto_trigger and trigger_app)
        else cap_label
    )

    before_metrics = capture_system_snapshot()
    before_state = capture_windows_settings_state()
    if is_auto_trigger:
        before_state["auto_triggered"] = True
    if trigger_app:
        before_state["trigger_app"] = str(trigger_app)

    snapshot = create_backup_snapshot(
        label=snap_label,
        capsule_id=capsule_id,
        before_state=before_state,
        changes_summary=[],
    )

    changes: List[str] = []
    if is_auto_trigger and trigger_app:
        changes.append(
            L(
                f"Tetikleyen Uygulama → {trigger_app} (Otomatik Kapsül)",
                f"Triggered by → {trigger_app} (Auto Capsule)",
            )
        )
        _log.info("Otomatik kapsül başlatıldı: %s (tetikleyen: %s, snapshot: %s)", capsule_id, trigger_app, snapshot.snapshot_id)
    warnings: List[str] = []
    extra_before: Dict[str, object] = {}

    if capsule_id == CAPSULE_GAMING:
        ok_p, err_p = _set_power_plan(POWER_HIGH)
        if ok_p:
            changes.append(L("Güç Planı → Yüksek Performans", "Power Plan → High Performance"))
        else:
            warnings.append(err_p)
        _apply_reg_writes(
            [_write_hkcu_dword(r"Software\Microsoft\GameBar", "AutoGameModeEnabled", 1)],
            L("Windows Oyun Modu → Etkin", "Windows Game Mode → Enabled"),
            changes,
            warnings,
        )
        _apply_reg_writes(
            [
                _write_hkcu_dword(r"System\GameConfigStore", "GameDVR_Enabled", 0),
                _write_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", 0),
            ],
            L("Xbox Game DVR → Kapalı", "Xbox Game DVR → Disabled"),
            changes,
            warnings,
        )
        _apply_reg_writes(
            [
                _write_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "EnableTransparency", 0),
                _write_hkcu_str(r"Control Panel\Desktop\WindowMetrics", "MinAnimate", "0"),
            ],
            L("Görsel Efektler → Düşük Gecikme Modu", "Visual Effects → Low-Latency Mode"),
            changes,
            warnings,
        )
        ok_c, msg_c = apply_windows_cooling_policy(active_cooling=True)
        if not ok_c:
            warnings.append(msg_c)
        ok_dns, err_dns = _flush_dns()
        if ok_dns:
            changes.append(L("DNS Önbelleği → Temizlendi", "DNS Cache → Flushed"))
        elif err_dns:
            warnings.append(L(f"DNS yenilenemedi: {err_dns}", f"DNS flush failed: {err_dns}"))

    elif capsule_id == CAPSULE_BALANCED:
        ok_p, err_p = _set_power_plan(POWER_BALANCED)
        if ok_p:
            changes.append(L("Güç Planı → Dengeli Günlük Kullanım", "Power Plan → Balanced Daily Use"))
        else:
            warnings.append(err_p)
        _apply_reg_writes(
            [
                _write_hkcu_dword(r"System\GameConfigStore", "GameDVR_Enabled", 0),
                _write_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", 0),
            ],
            L("Arka Plan Video Kaydı (Game DVR) → Kapalı (akıcı film/tarayıcı)", "Background Game DVR → Off (smooth video & browsing)"),
            changes,
            warnings,
        )
        _apply_reg_writes(
            [
                _write_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "EnableTransparency", 1),
                _write_hkcu_str(r"Control Panel\Desktop\WindowMetrics", "MinAnimate", "1"),
            ],
            L("Görsel Akıcılık → Standart Masaüstü Korundu", "Visual Fluidity → Smooth Desktop Preserved"),
            changes,
            warnings,
        )
        ok_c, msg_c = apply_windows_cooling_policy(active_cooling=False)
        if ok_c:
            changes.append(L("Soğutma Politikası → Sessiz & Serin Günlük Mod", "Cooling Policy → Quiet & Cool Daily Mode"))
        else:
            warnings.append(msg_c)
        ok_dns, err_dns = _flush_dns()
        if ok_dns:
            changes.append(L("DNS Önbelleği → Yenilendi (hızlı tarayıcı & sosyal medya)", "DNS Cache → Flushed (snappy web & social media)"))
        elif err_dns:
            warnings.append(L(f"DNS yenilenemedi: {err_dns}", f"DNS flush failed: {err_dns}"))

    elif capsule_id == CAPSULE_EDITING:
        ok_p, err_p = _set_power_plan(POWER_HIGH)
        if ok_p:
            changes.append(L("Güç Planı → Yüksek Performans", "Power Plan → High Performance"))
        else:
            warnings.append(err_p)
        _apply_reg_writes(
            [
                _write_hkcu_dword(r"Software\Microsoft\GameBar", "AutoGameModeEnabled", 1),
                _write_hkcu_dword(r"System\GameConfigStore", "GameDVR_Enabled", 0),
                _write_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", 0),
            ],
            L("Game DVR → Kapalı (GPU NVENC serbest)", "Game DVR → Off (GPU NVENC freed)"),
            changes,
            warnings,
        )
        _apply_reg_writes(
            [
                _write_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "EnableTransparency", 1),
                _write_hkcu_str(r"Control Panel\Desktop\WindowMetrics", "MinAnimate", "1"),
            ],
            L("Masaüstü Görsel Netliği → Korundu", "Desktop Visual Clarity → Preserved"),
            changes,
            warnings,
        )
        ok_c, msg_c = apply_windows_cooling_policy(active_cooling=True)
        if not ok_c:
            warnings.append(msg_c)
        ok_dns, err_dns = _flush_dns()
        if ok_dns:
            changes.append(L("DNS Önbelleği → Temizlendi", "DNS Cache → Flushed"))
        elif err_dns:
            warnings.append(L(f"DNS yenilenemedi: {err_dns}", f"DNS flush failed: {err_dns}"))

    elif capsule_id == CAPSULE_WORKSTATION:
        ok_p, err_p = _set_power_plan(POWER_BALANCED)
        if ok_p:
            changes.append(L("Güç Planı → Dengeli Verimlilik", "Power Plan → Balanced Efficiency"))
        else:
            warnings.append(err_p)
        _apply_reg_writes(
            [
                _write_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "EnableTransparency", 1),
                _write_hkcu_str(r"Control Panel\Desktop\WindowMetrics", "MinAnimate", "1"),
            ],
            L("Görsel Efektler → Standart Üretkenlik", "Visual Effects → Standard Productivity"),
            changes,
            warnings,
        )
        ok_dns, err_dns = _flush_dns()
        if ok_dns:
            changes.append(L("DNS Önbelleği → Temizlendi", "DNS Cache → Flushed"))
        elif err_dns:
            warnings.append(L(f"DNS yenilenemedi: {err_dns}", f"DNS flush failed: {err_dns}"))

    elif capsule_id == CAPSULE_CUSTOM:
        ok_p, err_p = _set_power_plan(POWER_HIGH)
        if ok_p:
            changes.append(L("Güç Planı → Yüksek Performans", "Power Plan → High Performance"))
        else:
            warnings.append(err_p)
        _apply_reg_writes(
            [
                _write_hkcu_dword(r"Software\Microsoft\GameBar", "AutoGameModeEnabled", 1),
                _write_hkcu_dword(r"System\GameConfigStore", "GameDVR_Enabled", 0),
                _write_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", 0),
            ],
            L("Oyun Modu Açık + Game DVR Kapalı", "Game Mode On + Game DVR Off"),
            changes,
            warnings,
        )
        ok_c, msg_c = apply_windows_cooling_policy(active_cooling=True)
        if not ok_c:
            warnings.append(msg_c)
        apps = list(custom_apps or load_settings().get("custom_capsule_apps", []))
        boosted = _boost_selected_processes(apps)
        if apps:
            changes.append(
                L(
                    f"Özel Uygulamalar ({len(apps)}): {boosted} çalışan süreç yüksek önceliğe alındı",
                    f"Custom Apps ({len(apps)}): boosted {boosted} active processes",
                )
            )
        else:
            changes.append(L("Özel uygulama seçilmedi — genel yüksek performans uygulandı", "No custom apps chosen — applied general high performance"))

    # Tüm kapsüllerde %100 GERİ ALINABİLİR geçici önbellek temizliği (Cleanup Restore Vault)
    temp_items = _build_reversible_temp_items(scan_result)
    cleanup_bk, moved_files, freed_bytes, _ = clean_disk_items_reversible(
        temp_items,
        label=L(f"{cap_label} Önbellek Temizliği", f"{cap_label} Cache Cleanup"),
    )
    if cleanup_bk is not None and moved_files > 0:
        extra_before["cleanup_batch_id"] = cleanup_bk.batch_id
        extra_before["cleanup_freed_bytes"] = int(freed_bytes)
        extra_before["cleanup_moved_files"] = int(moved_files)
        save_settings({"temp_cleaned_at": time.time(), "temp_summary": f"{format_bytes(freed_bytes)} / {moved_files:,}"})
        changes.append(
            L(
                f"Geri Alınabilir Önbellek Temizliği → {format_bytes(freed_bytes)} açıldı ({moved_files:,} dosya • Kasa: {cleanup_bk.batch_id})",
                f"Reversible Cache Cleanup → Freed {format_bytes(freed_bytes)} ({moved_files:,} files • Vault: {cleanup_bk.batch_id})",
            )
        )

    for w in warnings:
        changes.append(L(f"⚠ Uyarı: {w}", f"⚠ Warning: {w}"))

    save_settings({"active_capsule": capsule_id, "last_capsule_at": time.time()})
    update_snapshot_changes(snapshot.snapshot_id, changes, extra_before_state=extra_before or None)
    merged_before = dict(snapshot.before_state)
    merged_before.update(extra_before)
    after_metrics = capture_system_snapshot()
    after_state = capture_windows_settings_state()

    warn_note = (
        L(f" • {len(warnings)} uyarı oluştu ({warnings[0]})", f" • {len(warnings)} warning(s) ({warnings[0]})")
        if warnings
        else ""
    )
    summary = L(
        f"{cap_label} uygulandı ({len(changes)} adım • Otomatik yedek alındı — 1 tıkla geri alınabilir){warn_note}.",
        f"{cap_label} applied ({len(changes)} steps • Auto-snapshot saved — 1-click reversible){warn_note}.",
    )
    return CapsuleRunResult(
        capsule_id=capsule_id,
        ok=len(changes) > len(warnings),
        summary=summary,
        changes=tuple(changes),
        snapshot=BackupSnapshot(
            snapshot_id=snapshot.snapshot_id,
            created_at=snapshot.created_at,
            label=snapshot.label,
            capsule_id=snapshot.capsule_id,
            before_state=merged_before,
            changes_summary=tuple(changes),
            reverted=False,
        ),
        before_metrics=before_metrics,
        after_metrics=after_metrics,
        after_state=after_state,
    )


def _estimate_reclaimable_temp_cache(scan_result: Optional[ScanResult]) -> Tuple[int, int]:
    """Kapsül öncesi temizlenecek geçici önbellek boyutunu ve dosya sayısını sistemi değiştirmeden tahmin eder."""
    if scan_result is not None and scan_result.junk_categories:
        total_b = sum(max(0, int(c.total_bytes)) for c in scan_result.junk_categories)
        total_f = sum(max(0, int(c.file_count)) for c in scan_result.junk_categories)
        return total_b, total_f

    temp_dir = tempfile.gettempdir()
    total_b = 0
    total_f = 0
    try:
        with os.scandir(temp_dir) as it:
            for idx, entry in enumerate(it):
                if idx >= 450:
                    break
                try:
                    if entry.is_file(follow_symlinks=False):
                        total_b += entry.stat(follow_symlinks=False).st_size
                        total_f += 1
                except OSError:
                    continue
    except OSError:
        pass
    return total_b, total_f


def _count_matching_custom_processes(app_tokens: Sequence[str]) -> Tuple[int, int]:
    """Özel kapsül uygulamalarının çalışan süreç sayısını ve zaten yüksek öncelikte olanları salt okunur sayar."""
    if not app_tokens:
        return 0, 0
    tokens = [t.strip().lower() for t in app_tokens if str(t).strip()]
    if not tokens:
        return 0, 0
    total = 0
    already_high = 0
    high_classes = set()
    if sys.platform.startswith("win"):
        for attr in ("ABOVE_NORMAL_PRIORITY_CLASS", "HIGH_PRIORITY_CLASS", "REALTIME_PRIORITY_CLASS"):
            val = getattr(psutil, attr, None)
            if val is not None:
                high_classes.add(val)
    for proc in psutil.process_iter(["name", "nice"]):
        try:
            pname = str(proc.info.get("name") or "").lower()
            stem = Path(pname).stem
            if any(tok in pname or tok in stem or pname in tok for tok in tokens):
                total += 1
                if high_classes and proc.info.get("nice") in high_classes:
                    already_high += 1
        except (psutil.NoSuchProcess, psutil.AccessDenied, psutil.ZombieProcess, OSError):
            continue
    return total, already_high


def preview_capsule_changes(
    capsule_id: str,
    scan_result: Optional[ScanResult] = None,
    custom_apps: Optional[Sequence[str]] = None,
) -> CapsuleDryRunPreview:
    """Kapsülü uygulamadan önce sistemi HİÇ değiştirmeden Dry-Run (Simülasyon) önizlemesi üretir."""
    specs_map = {s.capsule_id: s for s in get_capsule_specs(custom_apps)}
    spec = specs_map.get(capsule_id)
    cap_title = spec.title if spec else capsule_id
    cap_icon = spec.icon if spec else "⚡"

    cur = capture_windows_settings_state()
    cur_guid = str(cur.get("power_guid", "")).lower()
    cur_power_name = str(cur.get("power_name") or L("Bilinmiyor", "Unknown"))
    cur_gm = int(cur.get("game_mode", 1))
    cur_dvr = int(cur.get("game_dvr", 1))
    cur_cap = int(cur.get("app_capture", 1))
    cur_trans = int(cur.get("transparency", 1))
    cur_anim = str(cur.get("min_animate", "1"))

    saved = load_settings()
    dns_flushed_at = float(saved.get("dns_flushed_at", 0.0) or 0.0)
    dns_recent = (time.time() - dns_flushed_at) < 900.0  # Son 15 dk içinde temizlendiyse zaten güncel

    est_bytes, est_files = _estimate_reclaimable_temp_cache(scan_result)
    est_human = format_bytes(est_bytes)
    apps = tuple(str(x).strip() for x in (custom_apps if custom_apps is not None else saved.get("custom_capsule_apps", [])) if str(x).strip())

    def _status(opt: bool) -> str:
        return L("Zaten Optimize", "Already Optimized") if opt else L("Değiştirilecek", "Will Change")

    items: List[DryRunSettingChange] = []

    # 1) Güç Planı
    if capsule_id in (CAPSULE_GAMING, CAPSULE_EDITING, CAPSULE_CUSTOM):
        tgt_guid, tgt_power = POWER_HIGH, L("Yüksek Performans", "High Performance")
    else:
        tgt_guid, tgt_power = POWER_BALANCED, L("Dengeli", "Balanced")
    power_opt = cur_guid == tgt_guid
    items.append(
        DryRunSettingChange(
            key="power_plan",
            category=L("Güç Planı", "Power Plan"),
            name=L("Windows Aktif Güç Planı", "Active Windows Power Plan"),
            current_value=cur_power_name,
            target_value=tgt_power,
            already_optimal=power_opt,
            status_label=_status(power_opt),
            reversible=True,
            detail=f"powercfg /setactive ({tgt_guid[:8]}...)",
        )
    )

    # 2) Windows Oyun Modu (gaming, editing, custom)
    if capsule_id in (CAPSULE_GAMING, CAPSULE_EDITING, CAPSULE_CUSTOM):
        gm_opt = cur_gm == 1
        items.append(
            DryRunSettingChange(
                key="game_mode",
                category=L("Windows Oyun Modu", "Windows Game Mode"),
                name="AutoGameModeEnabled",
                current_value=L(f"Açık ({cur_gm})", f"Enabled ({cur_gm})") if cur_gm == 1 else L(f"Kapalı ({cur_gm})", f"Disabled ({cur_gm})"),
                target_value=L("Açık (1)", "Enabled (1)"),
                already_optimal=gm_opt,
                status_label=_status(gm_opt),
                reversible=True,
                detail=r"HKCU\Software\Microsoft\GameBar\AutoGameModeEnabled",
            )
        )

    # 3) Xbox Game DVR (gaming, balanced, editing, custom)
    if capsule_id in (CAPSULE_GAMING, CAPSULE_BALANCED, CAPSULE_EDITING, CAPSULE_CUSTOM):
        dvr_opt = (cur_dvr == 0) and (cur_cap == 0)
        items.append(
            DryRunSettingChange(
                key="game_dvr",
                category=L("Xbox Game DVR", "Xbox Game DVR"),
                name=L("Arka Plan Video Kaydı (Game DVR)", "Background Capture (Game DVR)"),
                current_value=f"GameDVR_Enabled: {cur_dvr} • AppCapture: {cur_cap}",
                target_value="GameDVR_Enabled: 0 • AppCapture: 0",
                already_optimal=dvr_opt,
                status_label=_status(dvr_opt),
                reversible=True,
                detail=r"HKCU\System\GameConfigStore\GameDVR_Enabled",
            )
        )

    # 4) Görsel Efektler (gaming -> low latency, balanced/editing/workstation -> smooth desktop)
    if capsule_id == CAPSULE_GAMING:
        vis_opt = (cur_trans == 0) and (cur_anim == "0")
        items.append(
            DryRunSettingChange(
                key="visual_effects",
                category=L("Görsel Efektler", "Visual Effects"),
                name=L("Saydamlık & Pencere Animasyonları", "Transparency & Window Animations"),
                current_value=f"Transparency: {cur_trans} • MinAnimate: {cur_anim}",
                target_value="Transparency: 0 • MinAnimate: 0",
                already_optimal=vis_opt,
                status_label=_status(vis_opt),
                reversible=True,
                detail=L("Düşük DWM gecikmesi modu", "Low DWM latency mode"),
            )
        )
    elif capsule_id in (CAPSULE_BALANCED, CAPSULE_EDITING, CAPSULE_WORKSTATION):
        vis_opt = (cur_trans == 1) and (cur_anim == "1")
        items.append(
            DryRunSettingChange(
                key="visual_effects",
                category=L("Görsel Efektler", "Visual Effects"),
                name=L("Saydamlık & Pencere Animasyonları", "Transparency & Window Animations"),
                current_value=f"Transparency: {cur_trans} • MinAnimate: {cur_anim}",
                target_value="Transparency: 1 • MinAnimate: 1",
                already_optimal=vis_opt,
                status_label=_status(vis_opt),
                reversible=True,
                detail=L("Standart masaüstü görsel akıcılığı", "Standard desktop visual fluidity"),
            )
        )

    # 5) Soğutma Politikası (gaming, editing, custom -> Aktif; balanced -> Sessiz/Pasif)
    if capsule_id in (CAPSULE_GAMING, CAPSULE_EDITING, CAPSULE_CUSTOM, CAPSULE_BALANCED):
        want_active = capsule_id != CAPSULE_BALANCED
        cur_fan_prof = str(saved.get("fan_profile", "Otomatik"))
        cool_opt = (want_active and cur_fan_prof != "Sessiz") or ((not want_active) and cur_fan_prof == "Sessiz")
        items.append(
            DryRunSettingChange(
                key="cooling_policy",
                category=L("Soğutma Politikası", "Cooling Policy"),
                name=L("Sistem Termal / Fan Politikası", "System Thermal / Cooling Policy"),
                current_value=L("Sessiz / Pasif", "Quiet / Passive") if cur_fan_prof == "Sessiz" else L("Aktif Soğutma", "Active Cooling"),
                target_value=L("Aktif Soğutma", "Active Cooling") if want_active else L("Sessiz / Pasif Soğutma", "Quiet / Passive Cooling"),
                already_optimal=cool_opt,
                status_label=_status(cool_opt),
                reversible=True,
                detail="powercfg /SETACVALUEINDEX SUB_PROCESSOR SYSCOOLPOL",
            )
        )

    # 6) Özel Uygulama Süreç Önceliği (custom)
    matching_running = 0
    if capsule_id == CAPSULE_CUSTOM:
        matching_running, already_hi = _count_matching_custom_processes(apps)
        if not apps:
            items.append(
                DryRunSettingChange(
                    key="custom_apps_priority",
                    category=L("Süreç Önceliği", "Process Priority"),
                    name=L("Özel Uygulama CPU Önceliği", "Custom App CPU Priority"),
                    current_value=L("Uygulama seçilmedi", "No apps selected"),
                    target_value=L("Seçilen uygulamalar → Yüksek Öncelik", "Selected apps → Above Normal"),
                    already_optimal=False,
                    status_label=L("Seçim Gerekli", "Selection Needed"),
                    reversible=True,
                    detail=L("Süreç önceliği yalnızca çalışan uygulamalara oturum süresince uygulanır.", "Applied to running matching processes for the session."),
                )
            )
        else:
            prio_opt = matching_running > 0 and already_hi >= matching_running
            items.append(
                DryRunSettingChange(
                    key="custom_apps_priority",
                    category=L("Süreç Önceliği", "Process Priority"),
                    name=L(f"Özel Uygulamalar ({len(apps)} kayıtlı)", f"Custom Apps ({len(apps)} configured)"),
                    current_value=L(
                        f"{matching_running} çalışan süreç ({already_hi} yüksek öncelikte)",
                        f"{matching_running} running ({already_hi} already boosted)",
                    ),
                    target_value=L("ABOVE_NORMAL CPU Önceliği", "ABOVE_NORMAL CPU Priority"),
                    already_optimal=prio_opt,
                    status_label=_status(prio_opt),
                    reversible=True,
                    detail=", ".join(apps[:4]) + ("..." if len(apps) > 4 else ""),
                )
            )

    # 7) DNS Önbelleği (gaming, balanced, editing, workstation)
    if capsule_id in (CAPSULE_GAMING, CAPSULE_BALANCED, CAPSULE_EDITING, CAPSULE_WORKSTATION):
        items.append(
            DryRunSettingChange(
                key="dns_cache",
                category="DNS",
                name=L("DNS Çözümleyici Önbelleği", "DNS Resolver Cache"),
                current_value=L("Yakın zamanda yenilendi", "Recently flushed") if dns_recent else L("Mevcut önbellek", "Cached entries"),
                target_value=L("Yenilenir (ipconfig /flushdns)", "Flushed (ipconfig /flushdns)"),
                already_optimal=dns_recent,
                status_label=_status(dns_recent),
                reversible=True,
                detail=L("Güvenli ağ yenilemesi — bağlantı koparmaz, otomatik yeniden oluşur.", "Safe resolver refresh — automatically rebuilds on demand."),
            )
        )

    # 8) Geri Alınabilir Geçici Önbellek Temizliği (tüm kapsüller)
    cache_opt = est_bytes < 1024 * 1024
    items.append(
        DryRunSettingChange(
            key="temp_cache",
            category=L("Önbellek", "Cache"),
            name=L("Geçici Dosya & Sistem Önbelleği", "Temp Files & System Cache"),
            current_value=L("Temiz (< 1 MB)", "Clean (< 1 MB)") if cache_opt else L(f"{est_human} ({est_files:,} dosya)", f"{est_human} ({est_files:,} files)"),
            target_value=L("Değişiklik yok", "No change needed") if cache_opt else L("Geri Alınabilir Kasaya Taşınır", "Moved to Reversible Vault"),
            already_optimal=cache_opt,
            status_label=_status(cache_opt),
            reversible=True,
            detail=L("Dosyalar kalıcı silinmez; Snapshot geri alındığında orijinal konumuna döner.", "Files are vaulted, not permanently deleted; restored on snapshot revert."),
        )
    )

    will_change = sum(1 for it in items if not it.already_optimal)
    already_opt = sum(1 for it in items if it.already_optimal)
    rev_note = L(
        "%100 Geri Alınabilir — İşlem öncesi otomatik Snapshot + Geri Alınabilir Önbellek Kasası oluşturulur.",
        "100% Reversible — Automatic Snapshot + Reversible Cache Vault created before changes.",
    )
    return CapsuleDryRunPreview(
        capsule_id=capsule_id,
        capsule_title=cap_title,
        capsule_icon=cap_icon,
        items=tuple(items),
        will_change_count=will_change,
        already_optimal_count=already_opt,
        total_checks=len(items),
        estimated_cache_bytes=est_bytes,
        estimated_cache_human=est_human,
        estimated_cache_files=est_files,
        reversible=True,
        reversibility_summary=rev_note,
        custom_apps=apps,
        matching_running_apps=matching_running,
    )


def _fmt_signed_mb(mb: float) -> str:
    sign = "+" if mb > 0.05 else ("-" if mb < -0.05 else "")
    val = abs(mb)
    if val >= 1024.0:
        return f"{sign}{val / 1024.0:.2f} GB"
    return f"{sign}{val:.1f} MB"


def compute_capsule_delta(
    run_result: Optional[CapsuleRunResult] = None,
    *,
    before_metrics: Optional[Dict[str, float]] = None,
    after_metrics: Optional[Dict[str, float]] = None,
    before_state: Optional[Dict[str, Any]] = None,
    after_state: Optional[Dict[str, Any]] = None,
    changes: Optional[Sequence[str]] = None,
    snapshot_id: str = "",
    capsule_id: str = "",
) -> CapsuleDeltaReport:
    """run_capsule sonrası before_metrics, after_metrics ve before_state/after_state farklarını
    gerçek sistem etki kanıtı (Delta) olarak hesaplar."""
    if run_result is not None:
        b_met = dict(run_result.before_metrics)
        a_met = dict(run_result.after_metrics)
        b_st = dict(run_result.snapshot.before_state)
        a_st = dict(run_result.after_state) if run_result.after_state else capture_windows_settings_state()
        chg_list = list(run_result.changes)
        sid = run_result.snapshot.snapshot_id
        cid = run_result.capsule_id
    else:
        b_met = dict(before_metrics or {})
        a_met = dict(after_metrics or {})
        b_st = dict(before_state or {})
        a_st = dict(after_state) if after_state is not None else capture_windows_settings_state()
        chg_list = list(changes or [])
        sid = snapshot_id
        cid = capsule_id

    # Serbest RAM değişimi (+MB daha fazla boş RAM kazanıldığını gösterir)
    if "free_ram_mb" in b_met or "free_ram_mb" in a_met:
        ram_before = float(b_met.get("free_ram_mb", 0.0))
        ram_after = float(a_met.get("free_ram_mb", ram_before))
        ram_delta = round(ram_after - ram_before, 1)
    else:
        used_b = float(b_met.get("ram_used_mb", 0.0))
        used_a = float(a_met.get("ram_used_mb", used_b))
        ram_before = used_b
        ram_after = used_a
        ram_delta = round(used_b - used_a, 1)

    # Boş disk alanı kazanımı (+MB / +GB)
    disk_before_gb = float(b_met.get("disk_free_gb", float(b_met.get("disk_free_mb", 0.0)) / 1024.0))
    disk_after_gb = float(a_met.get("disk_free_gb", float(a_met.get("disk_free_mb", disk_before_gb * 1024.0)) / 1024.0))
    os_disk_delta_mb = (disk_after_gb - disk_before_gb) * 1024.0
    cleanup_freed_bytes = int(b_st.get("cleanup_freed_bytes", 0) or 0)
    cache_freed_mb = round(cleanup_freed_bytes / (1024.0 * 1024.0), 2)
    # NTFS disk kullanım sayacı anlık gecikme gösterebildiğinden kasa temizliği ile tutarlı en gerçek kazanımı göster
    disk_delta_mb = round(max(os_disk_delta_mb, cache_freed_mb) if cleanup_freed_bytes > 0 else os_disk_delta_mb, 1)

    # Süreç ve servis sayısı değişimi
    proc_b = int(round(float(b_met.get("process_count", 0.0))))
    proc_a = int(round(float(a_met.get("process_count", proc_b))))
    svc_b = int(round(float(b_met.get("running_services", 0.0))))
    svc_a = int(round(float(a_met.get("running_services", svc_b))))

    # before_state vs after_state gerçek ayar farkı karşılaştırması
    changed_items: List[Dict[str, str]] = []
    optimal_count = 0

    def _compare(label: str, before_val: Any, after_val: Any, b_disp: str, a_disp: str) -> None:
        nonlocal optimal_count
        if before_val != after_val:
            changed_items.append({"name": label, "before": b_disp, "after": a_disp})
        else:
            optimal_count += 1

    if "power_guid" in b_st and "power_guid" in a_st:
        _compare(
            L("Güç Planı", "Power Plan"),
            str(b_st.get("power_guid", "")).lower(),
            str(a_st.get("power_guid", "")).lower(),
            str(b_st.get("power_name") or b_st.get("power_guid")),
            str(a_st.get("power_name") or a_st.get("power_guid")),
        )
    if "game_mode" in b_st and "game_mode" in a_st:
        _compare(
            L("Windows Oyun Modu", "Windows Game Mode"),
            int(b_st.get("game_mode", 1)),
            int(a_st.get("game_mode", 1)),
            L("Açık", "On") if int(b_st.get("game_mode", 1)) == 1 else L("Kapalı", "Off"),
            L("Açık", "On") if int(a_st.get("game_mode", 1)) == 1 else L("Kapalı", "Off"),
        )
    if "game_dvr" in b_st and "game_dvr" in a_st:
        b_dvr = (int(b_st.get("game_dvr", 1)), int(b_st.get("app_capture", 1)))
        a_dvr = (int(a_st.get("game_dvr", 1)), int(a_st.get("app_capture", 1)))
        _compare(
            "Xbox Game DVR",
            b_dvr,
            a_dvr,
            f"DVR:{b_dvr[0]} / Cap:{b_dvr[1]}",
            f"DVR:{a_dvr[0]} / Cap:{a_dvr[1]}",
        )
    if "transparency" in b_st and "transparency" in a_st:
        b_vis = (int(b_st.get("transparency", 1)), str(b_st.get("min_animate", "1")))
        a_vis = (int(a_st.get("transparency", 1)), str(a_st.get("min_animate", "1")))
        _compare(
            L("Görsel Efektler", "Visual Effects"),
            b_vis,
            a_vis,
            f"Trans:{b_vis[0]} / Anim:{b_vis[1]}",
            f"Trans:{a_vis[0]} / Anim:{a_vis[1]}",
        )

    # DNS yenileme / önbellek temizliği / süreç önceliği gibi durum dışı gerçek aksiyonları ekle
    cleanup_batch_id = str(b_st.get("cleanup_batch_id", "") or "")
    if cleanup_freed_bytes > 0:
        changed_items.append(
            {
                "name": L("Önbellek Temizliği", "Cache Cleanup"),
                "before": format_bytes(cleanup_freed_bytes),
                "after": L("Kasaya Taşındı ✓", "Vaulted ✓"),
            }
        )
    if any("DNS" in c for c in chg_list):
        changed_items.append(
            {
                "name": L("DNS Önbelleği", "DNS Cache"),
                "before": L("Önbellekli", "Cached"),
                "after": L("Yenilendi ✓", "Flushed ✓"),
            }
        )

    specs_map = {s.capsule_id: s.title for s in get_capsule_specs()}
    return CapsuleDeltaReport(
        capsule_id=cid,
        capsule_title=specs_map.get(cid, cid),
        snapshot_id=sid,
        reversible=bool(sid),
        cleanup_batch_id=cleanup_batch_id,
        ram_before_mb=round(ram_before, 1),
        ram_after_mb=round(ram_after, 1),
        ram_delta_mb=ram_delta,
        ram_delta_text=_fmt_signed_mb(ram_delta),
        disk_before_gb=round(disk_before_gb, 2),
        disk_after_gb=round(disk_after_gb, 2),
        disk_delta_mb=disk_delta_mb,
        disk_delta_text=_fmt_signed_mb(disk_delta_mb),
        cache_freed_mb=cache_freed_mb,
        process_before=proc_b,
        process_after=proc_a,
        process_delta=proc_a - proc_b,
        service_before=svc_b,
        service_after=svc_a,
        service_delta=svc_a - svc_b,
        changed_settings_count=len(changed_items),
        already_optimal_count=optimal_count,
        changed_settings=tuple(changed_items),
        summary_actions=tuple(chg_list),
    )


def build_quick_health_categories(scan_result: Optional[ScanResult]) -> List[QuickCheckCategory]:
    """1 Dakikalık Hızlı Bakım için 5 net, sakin ve seçilebilir sağlık kategorisi üretir."""
    if scan_result is None:
        return [
            QuickCheckCategory("cache", "🧹", L("Önbellek & Geçici Dosyalar", "Caches & Temp Files"), L("Taramaya hazır", "Ready to scan"), L("%TEMP%, tarayıcı ve sistem önbellekleri", "%TEMP%, browser & app caches"), "info", True, "Gelişmiş Araçlar"),
            QuickCheckCategory("duplicates", "❐", L("Gereksiz Dosyalar", "Unnecessary Files"), L("Taramaya hazır", "Ready to scan"), L("C: ve D: disklerinde AI açıklamalı gereksiz dosya analizi", "AI-explained unnecessary file scan on C: & D:"), "info", False, "Gereksiz Dosyalar"),
            QuickCheckCategory("performance", "⚡", L("Güç, Oyun Modu & Game DVR", "Power, Game Mode & Game DVR"), L("Kontrol edilecek", "Pending check"), L("Arka plan gecikmesi ve sistem tepki ayarları", "Latency & responsiveness settings"), "info", True, "Kapsül Merkezi"),
            QuickCheckCategory("bloat", "🛡", L("Arka Plan Bloatware & Servisler", "Background Bloat & Services"), L("Taramaya hazır", "Ready to scan"), L("OEM yazılımları, WebView2 ve çalışan servis yükü", "OEM preinstalls, WebView2 & service load"), "info", False, "Gelişmiş Araçlar"),
            QuickCheckCategory("drivers_sys", "⚙", L("Sürücüler & Güvenlik", "Drivers & Security"), L("Taramaya hazır", "Ready to scan"), L("Windows Defender, sistem bütünlüğü ve sürücüler", "Windows Defender, integrity & drivers"), "info", False, "Gelişmiş Araçlar"),
        ]

    # 1) Cache
    jb = scan_result.total_junk_bytes
    jf = scan_result.total_junk_files
    cache_warn = jb >= 50 * 1024 * 1024
    c1 = QuickCheckCategory(
        "cache",
        "🧹",
        L("Önbellek & Geçici Dosyalar", "Caches & Temp Files"),
        L(f"{format_bytes(jb)} temizlenebilir", f"{format_bytes(jb)} reclaimable") if cache_warn else L("Temiz ✓", "Clean ✓"),
        L(f"{jf:,} geçici dosya bulundu • Tek tıkla güvenle temizlenir", f"{jf:,} temp files found • Safe 1-click cleanup"),
        "warn" if cache_warn else "clean",
        True,
        "Gelişmiş Araçlar",
    )

    # 2) Duplicates
    df = scan_result.total_duplicate_files
    db = scan_result.total_duplicate_bytes
    c2 = QuickCheckCategory(
        "duplicates",
        "❐",
        L("Gereksiz Dosyalar", "Unnecessary Files"),
        L(f"{df} kopya ({format_bytes(db)})", f"{df} files ({format_bytes(db)})") if df > 0 else L("Temiz ✓", "Clean ✓"),
        L("Her grupta AI Güven Kutusu ile tereddütsüz inceleyin", "Review confidently with AI Help Box per group"),
        "warn" if df > 0 else "clean",
        False,
        "Gereksiz Dosyalar",
    )

    # 3) Performance settings (live check)
    cur_state = capture_windows_settings_state()
    dvr_on = cur_state.get("game_dvr", 1) != 0 or cur_state.get("app_capture", 1) != 0
    gm_off = cur_state.get("game_mode", 1) != 1
    perf_issues = (1 if dvr_on else 0) + (1 if gm_off else 0)
    c3 = QuickCheckCategory(
        "performance",
        "⚡",
        L("Güç, Oyun Modu & Game DVR", "Power, Game Mode & Game DVR"),
        L(f"{perf_issues} ayar iyileştirilebilir", f"{perf_issues} tweaks available") if perf_issues > 0 else L("Optimize ✓", "Optimal ✓"),
        L(f"Aktif plan: {cur_state.get('power_name', '—')} • Otomatik yedekle düzeltilir", f"Active plan: {cur_state.get('power_name', '—')} • Fixed with auto-backup"),
        "warn" if perf_issues > 0 else "clean",
        True,
        "Kapsül Merkezi",
    )

    # 4) Bloat & Services
    vc = scan_result.villain_count
    svcs = scan_result.running_services_count
    bloat_warn = vc > 0 or svcs > 165
    c4 = QuickCheckCategory(
        "bloat",
        "🛡",
        L("Arka Plan Bloatware & Servisler", "Background Bloat & Services"),
        L(f"{vc} uyarı • {svcs} servis", f"{vc} alerts • {svcs} services") if bloat_warn else L(f"Normal ({svcs} servis) ✓", f"Normal ({svcs} services) ✓"),
        L("OEM bloatware, Copilot+, WebView2 ve geliştirici disk radarı", "OEM bloatware, Copilot+, WebView2 & dev disk radar"),
        "warn" if bloat_warn else "clean",
        False,
        "Gelişmiş Araçlar",
    )

    # 5) Security & Drivers
    sec_ok = scan_result.defender_enabled
    c5 = QuickCheckCategory(
        "drivers_sys",
        "⚙",
        L("Sürücüler & Güvenlik", "Drivers & Security"),
        L("Defender Etkin ✓", "Defender Active ✓") if sec_ok else L("Defender Kapalı !", "Defender Off !"),
        L("Sistem bütünlüğü ve donanım sürücü güncellik kontrolü", "System integrity & hardware driver freshness"),
        "clean" if sec_ok else "warn",
        False,
        "Gelişmiş Araçlar",
    )

    return [c1, c2, c3, c4, c5]


def run_quick_health_fix(
    selected_cat_ids: Sequence[str],
    scan_result: Optional[ScanResult],
) -> Tuple[bool, str, BackupSnapshot]:
    """1 Dakikalık Hızlı Bakım'da seçili kategorileri otomatik yedek alarak düzeltir."""
    before_state = capture_windows_settings_state()
    snapshot = create_backup_snapshot(
        label=L("⚡ 1 Dakikalık Hızlı Bakım", "⚡ 1-Minute Quick Health Fix"),
        capsule_id="quick_check",
        before_state=before_state,
        changes_summary=[],
    )
    changes: List[str] = []
    warnings: List[str] = []
    extra_before: Dict[str, object] = {}

    if "cache" in selected_cat_ids:
        temp_items = _build_reversible_temp_items(scan_result)
        cleanup_bk, moved_files, freed_bytes, _ = clean_disk_items_reversible(
            temp_items,
            label=L("⚡ Hızlı Bakım Önbellek Temizliği", "⚡ Quick Health Cache Cleanup"),
        )
        if cleanup_bk is not None and moved_files > 0:
            extra_before["cleanup_batch_id"] = cleanup_bk.batch_id
        save_settings({"temp_cleaned_at": time.time(), "temp_summary": f"{format_bytes(freed_bytes)} / {moved_files:,}"})
        changes.append(
            L(
                f"Önbellek geri alınabilir kasaya taşınarak temizlendi: {format_bytes(freed_bytes)} ({moved_files:,} dosya)",
                f"Caches cleaned reversibly: {format_bytes(freed_bytes)} ({moved_files:,} files)",
            )
        )

    if "performance" in selected_cat_ids:
        _apply_reg_writes(
            [
                _write_hkcu_dword(r"Software\Microsoft\GameBar", "AutoGameModeEnabled", 1),
                _write_hkcu_dword(r"System\GameConfigStore", "GameDVR_Enabled", 0),
                _write_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", 0),
            ],
            L("Oyun Modu açıldı ve Game DVR kapatıldı", "Enabled Game Mode and disabled Game DVR"),
            changes,
            warnings,
        )
        ok_dns, err_dns = _flush_dns()
        if ok_dns:
            changes.append(L("DNS önbelleği yenilendi", "Flushed DNS cache"))
        elif err_dns:
            warnings.append(L(f"DNS yenilenemedi: {err_dns}", f"DNS flush failed: {err_dns}"))

    if not changes and not warnings:
        changes.append(L("Otomatik düzeltilecek seçili kalem zaten temiz", "Selected auto-fixable items are already clean"))

    for w in warnings:
        changes.append(L(f"⚠ Uyarı: {w}", f"⚠ Warning: {w}"))

    update_snapshot_changes(snapshot.snapshot_id, changes, extra_before_state=extra_before or None)
    msg = L(
        f"Hızlı Bakım tamamlandı: {' • '.join(changes)} (Yedek kaydedildi — geri alınabilir).",
        f"Quick Fix complete: {' • '.join(changes)} (Snapshot saved — 1-click reversible).",
    )
    return True, msg, snapshot


# ------------------------------------------------------------------
# Açıklanabilir AI Duplicate Güven & Karar Kutusu (Help Box Motoru)
# ------------------------------------------------------------------
_PROJECT_PATH_KEYWORDS = (
    ".dra",
    "mediafiles",
    "premiere",
    "davinci",
    "after effects",
    "adobe",
    "projects",
    "project",
    "assets",
    "unity",
    "unreal",
    "blender",
    "footage",
    "source",
    "src",
    "repository",
    "repo",
)

_COPY_NAME_PATTERN = re.compile(
    r"(\(\d+\)|-\s*copy|-\s*kopya|\bcopy\b|\bkopya\b|^[0-9a-f]{6,}-)",
    re.IGNORECASE,
)


def analyze_duplicate_safety(group: DuplicateGroup) -> DuplicateSafetyAdvice:
    """
    Bir artık/kopya dosya grubunu insan diliyle analiz eder:
    - Neden kopya oluşmuş?
    - Hangisini tutmalı, alttakini silerse ne olur?
    - Proje/kurgu klasöründeyse sarı dikkat uyarısı verip varsayılan tikini kaldırır!
    """
    orig_p = Path(group.original_path)
    orig_dir_low = str(orig_p.parent).lower()
    copy_paths = [Path(c.path) for c in group.copies]

    # 1) Kopyalardan herhangi biri aktif bir kurgu / proje / asset klasöründe mi?
    project_hit: Optional[str] = None
    for cp in copy_paths:
        cp_low = str(cp.parent).lower()
        for kw in _PROJECT_PATH_KEYWORDS:
            if kw in cp_low:
                project_hit = kw
                break
        if project_hit:
            break

    if project_hit is not None:
        return DuplicateSafetyAdvice(
            risk_level="caution",
            badge_text=L("⚠ Proje Klasörü — Kontrol Et", "⚠ Project Folder — Check First"),
            why_duplicate=L(
                f"Bu dosya '{project_hit}' içeren bir proje/kurgu klasöründe kopyalanmış (SHA-256 içeriği %100 aynı).",
                f"This copy lives inside a project/editing folder ('{project_hit}') with 100% identical SHA-256 content.",
            ),
            safe_recommendation=L(
                "Güvenlik için tikini kapalı bıraktık. Kurgu/proje yazılımın alttaki yolu kullanıyorsa silme; kullanmıyorsa Geri Dönüşüm Kutusuna güvenle gönderebilirsin.",
                "Left unchecked for safety. Keep it if your editor/project links to this path; otherwise you can safely recycle it.",
            ),
            default_selected=False,
        )

    # 2) İndirilenler'de `(1)`, `- Copy`, `- Kopya` veya hash önekiyle ikinci kez inmiş mi?
    all_in_downloads = all("downloads" in str(cp.parent).lower() for cp in copy_paths)
    has_copy_pattern = any(_COPY_NAME_PATTERN.search(cp.name) for cp in copy_paths)

    if has_copy_pattern:
        return DuplicateSafetyAdvice(
            risk_level="safe",
            badge_text=L("✓ Güvenle Silinebilir", "✓ Safe to Delete"),
            why_duplicate=L(
                "Aynı dosya adı ekiyle ('(1)', 'Copy/Kopya' veya indirme öneki) ikinci kez kaydedilmiş — içerik %100 birebir aynı.",
                "Saved a second time with a duplicate suffix ('(1)', 'Copy', or download prefix) — 100% bit-identical content.",
            ),
            safe_recommendation=L(
                f"Üstteki ORİJİNAL ({orig_p.parent.name}) korunur. Alttaki kopyayı silersen hiçbir veri kaybetmezsin; üstelik Geri Dönüşüm Kutusundan her an geri alabilirsin.",
                f"The top ORIGINAL ({orig_p.parent.name}) is kept safe. Deleting the copy below loses zero data and stays reversible in Recycle Bin.",
            ),
            default_selected=True,
        )

    if all_in_downloads and "downloads" not in orig_dir_low:
        return DuplicateSafetyAdvice(
            risk_level="safe",
            badge_text=L("✓ Güvenle Silinebilir", "✓ Safe to Delete"),
            why_duplicate=L(
                f"Dosya zaten kalıcı klasöründe ({orig_p.parent.name}) kayıtlı; İndirilenler'deki kopya fazlalık olarak kalmış.",
                f"File is already stored in your permanent folder ({orig_p.parent.name}); the Downloads copy is leftover.",
            ),
            safe_recommendation=L(
                "Üstteki ORİJİNAL korunur. Alttaki İndirilenler kopyasını silersen hiçbir belge/medya kaybetmezsin.",
                "The top ORIGINAL stays untouched. Removing the Downloads copy below causes zero data loss.",
            ),
            default_selected=True,
        )

    return DuplicateSafetyAdvice(
        risk_level="safe",
        badge_text=L("✓ Birebir Kopya (Güvenli)", "✓ Exact Duplicate (Safe)"),
        why_duplicate=L(
            "İki farklı konumda SHA-256 doğrulamasına göre bayt-bayt %100 aynı dosya bulundu.",
            "SHA-256 verified 100% byte-for-byte identical copies across different folders.",
        ),
        safe_recommendation=L(
            f"Daha eski/kısa yoldaki ORİJİNAL ({orig_p.parent.name}) korunur. Alttakini silersen dosyanın tam kopyası kalmaya devam eder (Geri Dönüşüm Kutusuna taşınır).",
            f"The earlier/shorter ORIGINAL ({orig_p.parent.name}) is preserved. Deleting the copy below keeps your file intact (sent to Recycle Bin).",
        ),
        default_selected=True,
    )


# ------------------------------------------------------------------
# Sistem İzleme Bulguları Otomatik Uygulama Motoru (Onay Pop-Up + Güvenli Auto-Fix)
# ------------------------------------------------------------------
@dataclass(frozen=True)
class FindingAutoFixPlan:
    finding_id: str
    action_title: str
    steps: Tuple[str, ...]
    safety_note: str
    warning_note: str = ""


_LARGE_DL_EXTS = {".exe", ".msi", ".msix", ".zip", ".rar", ".7z", ".iso", ".cab"}

_KEEP_STARTUP_KEYWORDS = (
    "security",
    "defender",
    "realtek",
    "nvidia",
    "amd",
    "intel",
    "onedrive",
    "coreoptimizer",
    "windows",
    "audio",
    "synaptics",
    "touchpad",
    "bluetooth",
    "hid",
)

_OEM_HELPER_KEYWORDS = (
    "hpsupport",
    "hpjumpstart",
    "dellsupport",
    "supportassist",
    "lenovovantage",
    "imcontroller",
    "armourycrate",
    "acercare",
)

_WEBVIEW_HELPER_KEYWORDS = (
    "msedgewebview2",
    "ms-teams",
    "crossdeviceservice",
    "widgetservice",
    "widgets",
)


def _find_large_download_files(min_bytes: int = 50 * 1024 * 1024) -> List[Tuple[Path, int]]:
    dl_dir = Path.home() / "Downloads"
    found: List[Tuple[Path, int]] = []
    if not dl_dir.exists() or not dl_dir.is_dir():
        return found
    try:
        for entry in dl_dir.iterdir():
            try:
                if entry.is_file() and not entry.is_symlink() and entry.suffix.lower() in _LARGE_DL_EXTS:
                    sz = entry.stat().st_size
                    if sz >= min_bytes:
                        found.append((entry, sz))
            except OSError:
                continue
    except OSError:
        pass
    found.sort(key=lambda pair: pair[1], reverse=True)
    return found


def _get_disableable_hkcu_startup_entries() -> List[Tuple[str, str]]:
    if winreg is None:
        return []
    items: List[Tuple[str, str]] = []
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Run") as key:
            idx = 0
            while True:
                try:
                    name, val, _ = winreg.EnumValue(key, idx)
                    idx += 1
                    low = f"{name} {val}".lower()
                    if any(k in low for k in _KEEP_STARTUP_KEYWORDS):
                        continue
                    items.append((str(name), str(val)))
                except OSError:
                    break
    except OSError:
        pass
    return items


def _empty_process_working_set(pid: int) -> bool:
    if not sys.platform.startswith("win"):
        return False
    PROCESS_SET_QUOTA = 0x0100
    PROCESS_QUERY_INFORMATION = 0x0400
    try:
        kernel32 = ctypes.windll.kernel32
        psapi = ctypes.windll.psapi
        handle = kernel32.OpenProcess(PROCESS_SET_QUOTA | PROCESS_QUERY_INFORMATION, False, int(pid))
        if not handle:
            return False
        try:
            return bool(psapi.EmptyWorkingSet(handle))
        finally:
            kernel32.CloseHandle(handle)
    except Exception:
        return False


def _optimize_background_processes(
    keywords: Tuple[str, ...],
    safe_terminate_keywords: Tuple[str, ...] = (),
    trim_all_non_critical: bool = False,
) -> Tuple[int, int, float]:
    """Arka plan süreçlerinin önceliğini düşürür, RAM kullanımını sıkıştırır ve yalnızca güvenli yardımcı araçları durdurur."""
    my_pid = os.getpid()
    ram_before = psutil.virtual_memory().used / (1024.0 * 1024.0)
    trimmed = 0
    stopped = 0
    protected_procs = {
        "system",
        "idle",
        "registry",
        "smss.exe",
        "csrss.exe",
        "wininit.exe",
        "services.exe",
        "lsass.exe",
        "svchost.exe",
        "explorer.exe",
        "dwm.exe",
        "audiodg.exe",
        "taskmgr.exe",
    }

    for proc in psutil.process_iter(["pid", "name"]):
        try:
            pid = int(proc.info.get("pid") or 0)
            if pid <= 4 or pid == my_pid:
                continue
            pname = str(proc.info.get("name") or "").lower()
            if not pname or pname in protected_procs:
                continue

            if safe_terminate_keywords and any(tk in pname for tk in safe_terminate_keywords):
                try:
                    proc.terminate()
                    stopped += 1
                    continue
                except (psutil.AccessDenied, psutil.NoSuchProcess):
                    pass

            matched = trim_all_non_critical or any(kw in pname for kw in keywords)
            if not matched:
                continue

            if not trim_all_non_critical:
                try:
                    proc.nice(psutil.BELOW_NORMAL_PRIORITY_CLASS if sys.platform.startswith("win") else 10)
                except (psutil.AccessDenied, psutil.NoSuchProcess, AttributeError):
                    pass

            if _empty_process_working_set(pid):
                trimmed += 1
        except (psutil.NoSuchProcess, psutil.AccessDenied, psutil.ZombieProcess):
            continue

    time.sleep(0.25)
    ram_after = psutil.virtual_memory().used / (1024.0 * 1024.0)
    freed_mb = max(0.0, ram_before - ram_after)
    return trimmed, stopped, freed_mb


def describe_finding_auto_fix(
    finding: DiagnosticFinding,
    scan_result: Optional[ScanResult],
) -> FindingAutoFixPlan:
    """Bulguya 'Uygula' denmeden önce pop-up onay penceresinde gösterilecek gerçek otomatik işlem planını oluşturur."""
    rid = finding.rec_id

    if rid == "find_junk" or finding.action_type == "clean_cache":
        sz = format_bytes(scan_result.total_junk_bytes) if scan_result else ""
        return FindingAutoFixPlan(
            finding_id=rid,
            action_title=L("C: Geçici Dosya ve Önbellekleri Otomatik Temizle", "Auto-Clean C: Temp & App Caches"),
            steps=(
                L(
                    f"C: diskindeki tüm tarayıcı, GPU, sistem ve geliştirici önbellekleri ({sz or 'geçici dosyalar'}) otomatik temizlenecek.",
                    f"All C: browser, GPU, system, and developer caches ({sz or 'temp files'}) will be cleaned automatically.",
                ),
                L("Tarayıcı çerezlerine ve açık uygulamalara dokunulmaz (kilitli dosyalar güvenle atlanır).", "Browser cookies and in-use files are left untouched."),
                L("Temizlenen tüm dosyalar Core Optimizer Geri Alma Kasasına yedeklenir.", "All cleaned files are stored in the Core Optimizer Undo Vault."),
            ),
            safety_note=L("✓ %100 Geri Alınabilir: Disk Temizleme veya Yedek & Geri Al sekmesinden tek tıkla geri yüklenebilir.", "✓ 100% Reversible: Restore anytime in 1 click from Disk Cleanup or Backup & Revert."),
        )

    if rid == "find_duplicates" or finding.action_type == "goto_duplicates":
        safe_cnt = 0
        safe_bytes = 0
        caution_cnt = 0
        if scan_result:
            for g in scan_result.duplicate_groups:
                adv = analyze_duplicate_safety(g)
                if adv.risk_level == "safe":
                    safe_cnt += len(g.copies)
                    safe_bytes += sum(c.size_bytes for c in g.copies)
                else:
                    caution_cnt += len(g.copies)
        steps = [
            L(
                f"C: diskindeki güvenli {safe_cnt} yinelenen kopya ({format_bytes(safe_bytes)}) otomatik olarak Geri Dönüşüm Kutusuna taşınacak.",
                f"{safe_cnt} verified safe duplicate copies on C: ({format_bytes(safe_bytes)}) will be moved to the Windows Recycle Bin.",
            ),
            L("Her gruptaki ORİJİNAL dosya kesinlikle korunur.", "The ORIGINAL file in every group is strictly preserved."),
        ]
        if caution_cnt > 0:
            steps.append(
                L(
                    f"Proje/kurgu klasöründeki {caution_cnt} hassas kopya güvenlik için OTOMATİK ATLANACAK.",
                    f"{caution_cnt} sensitive project/editing copies will be AUTOMATICALLY SKIPPED for safety.",
                )
            )
        return FindingAutoFixPlan(
            finding_id=rid,
            action_title=L("Güvenli Yinelenen Dosyaları Otomatik Temizle", "Auto-Recycle Safe Duplicate Files"),
            steps=tuple(steps),
            safety_note=L("✓ %100 Geri Alınabilir: Dosyalar kalıcı silinmez, Windows Geri Dönüşüm Kutusuna taşınır.", "✓ 100% Reversible: Never permanently deleted — sent to the Windows Recycle Bin."),
        )

    if rid == "find_large_dl" or finding.action_type == "open_downloads":
        all_dl = analyze_downloads_lifecycle(min_size_mb=15.0)
        rec_dl = [it for it in all_dl if it.default_selected and not it.protected]
        prot_cnt = sum(1 for it in all_dl if it.protected)
        total_b = sum(it.size_bytes for it in rec_dl)
        names_preview = ", ".join(f"{it.name} ({it.status_label})" for it in rec_dl[:3])
        if len(rec_dl) > 3:
            names_preview += f" (+{len(rec_dl) - 3})"
        return FindingAutoFixPlan(
            finding_id=rid,
            action_title=L("İndirilenler'deki Eski / Kurulu Kurulum Dosyalarını Temizle", "Recycle Old / Already-Installed Downloads"),
            steps=(
                L(
                    f"Yaşam döngüsü analizine göre {len(rec_dl)} eski veya zaten kurulu uygulama kurulumu ({format_bytes(total_b)}) Windows Geri Dönüşüm Kutusuna taşınacak.",
                    f"{len(rec_dl)} old or already-installed downloads ({format_bytes(total_b)}) will be moved to the Windows Recycle Bin.",
                ),
                L(f"Hedef dosyalar: {names_preview or 'Önerilen eski kurulum/arşiv bulunmuyor'}", f"Targets: {names_preview or 'No recommended old installers/archives'}"),
                L(
                    f"Koruma kuralı: Son 14 gün içinde inen veya olası proje/kaynak arşivi olan {prot_cnt} dosya otomatik olarak korunur.",
                    f"Protection rule: {prot_cnt} recent (<14d) or project/source archive file(s) are automatically protected.",
                ),
            ),
            safety_note=L("✓ %100 Geri Alınabilir: Tüm dosyalar Geri Dönüşüm Kutusuna taşınır ve denetim günlüğüne kaydedilir.", "✓ 100% Reversible: All files move to the Windows Recycle Bin and are logged."),
        )

    if rid == "find_startup" or (finding.action_type == "open_startup" and rid != "villain_webview_cluster"):
        entries = _get_disableable_hkcu_startup_entries()
        sample = ", ".join(n for n, _ in entries[:5])
        if len(entries) > 5:
            sample += f" (+{len(entries) - 5})"
        return FindingAutoFixPlan(
            finding_id=rid,
            action_title=L("Gereksiz Başlangıç Uygulamalarını Otomatik Kapat", "Auto-Disable Non-Essential Startup Apps"),
            steps=(
                L(
                    f"Kullanıcı başlangıç listesindeki (HKCU\\Run) sistem dışı {len(entries)} uygulama otomatik olarak başlangıçtan kaldırılacak.",
                    f"{len(entries)} non-essential user startup apps (HKCU\\Run) will be automatically disabled at Windows boot.",
                ),
                L(f"Etkilenecek kayıtlar: {sample or 'Sistem dışı başlangıç kayıtları'}", f"Affected entries: {sample or 'Non-essential startup entries'}"),
                L("Windows Defender, ses/ekran kartı sürücüleri ve OneDrive otomatik olarak KORUNUR.", "Windows Defender, audio/GPU drivers, and OneDrive are automatically PROTECTED."),
            ),
            safety_note=L("✓ %100 Geri Alınabilir: Tüm eski başlangıç kayıtları snapshot yedeğine yazılır; 'Yedek & Geri Al'dan tek tıkla geri açılabilir.", "✓ 100% Reversible: All original entries are saved to a Snapshot and can be restored in 1 click."),
        )

    if rid == "villain_oem_bloat":
        return FindingAutoFixPlan(
            finding_id=rid,
            action_title=L("OEM Yardımcı Süreçlerini Otomatik Sınırla & RAM Boşalt", "Auto-Throttle OEM Helpers & Reclaim RAM"),
            steps=(
                L("Arka plandaki OEM yardımcı süreçlerinin (ArmouryCrate, HP/Dell/Lenovo yardımcıları) CPU önceliği 'Normalin Altı'na çekilecek.", "Background OEM helper processes (ArmouryCrate, HP/Dell/Lenovo helpers) will be lowered to Below-Normal CPU priority."),
                L("Bu süreçlerin şişmiş çalışma belleği (Working Set RAM) Win32 bellek sıkıştırma ile anında serbest bırakılacak.", "Bloated working-set RAM of these processes will be trimmed immediately via Win32 memory trimming."),
                L("Donanım sürücüleri ve fan kontrolleri bozulmadan çalışmaya devam eder.", "Hardware drivers and fan controls remain intact."),
            ),
            safety_note=L("✓ Güvenli & Geri Alınabilir: Uygulamalar kaldırılmaz; yalnızca arka plan yükleri anında hafifletilir.", "✓ Safe & Non-Destructive: No apps are uninstalled; background load is trimmed immediately."),
        )

    if rid == "villain_webview_cluster":
        return FindingAutoFixPlan(
            finding_id=rid,
            action_title=L("WebView2 / Widgets Arka Plan Kümesini Otomatik Hafiflet", "Auto-Trim WebView2 & Widgets Background Cluster"),
            steps=(
                L("Boşta duran Windows Widgets ve Phone Link yardımcı süreçleri güvenle sonlandırılacak.", "Idle Windows Widgets and Phone Link background helpers will be safely terminated."),
                L("Kalan arka plan msedgewebview2 süreçlerinin RAM belleği sıkıştırılıp CPU önceliği düşürülecek.", "Remaining background msedgewebview2 helpers will have their RAM trimmed and CPU priority lowered."),
                L("Windows Görev Çubuğu Widgets otomatik başlatması yedek alınarak kapatılacak.", "Windows Taskbar Widgets auto-launch will be disabled after taking an automatic snapshot."),
            ),
            safety_note=L("✓ %100 Geri Alınabilir: Yedek & Geri Al sekmesinden tek tıkla eski haline döndürülebilir.", "✓ 100% Reversible: Restore Widgets and previous state in 1 click from Backup & Revert."),
        )

    if rid in ("find_ram_high", "find_ram_cap", "villain_copilot_host", "villain_onedrive", "villain_wsearch", "villain_trial_av", "villain_services_high"):
        return FindingAutoFixPlan(
            finding_id=rid,
            action_title=L("Arka Plan RAM & Süreç Optimizasyonunu Otomatik Uygula", "Auto-Optimize Background RAM & Processes"),
            steps=(
                L("Kritik olmayan arka plan süreçlerinin çalışma belleği (Working Set RAM) Win32 API ile anında sıkıştırılıp boşaltılacak.", "Non-critical background process working-set RAM will be trimmed immediately via Win32 API."),
                L("Yoğun arka plan yardımcı süreçlerinin (AI Host / Search / OneDrive / Deneme AV) CPU önceliği dengelenecek (veri kaybı olmaz).", "Heavy background helpers (AI Host / Search / OneDrive / Trial AV) will be throttled without touching your files."),
                L("Sistem geçici dosyaları (%TEMP%) geri alma kasasına yedeklenerek temizlenecek.", "Safe system temporary files (%TEMP%) will be cleaned into the Undo Vault."),
            ),
            safety_note=L("✓ Güvenli & Geri Alınabilir: Açık belgelerinize veya OneDrive dosyalarınıza dokunulmaz.", "✓ Safe & Reversible: Open documents and OneDrive files are never touched."),
        )

    if rid in ("find_disk_low", "find_disk_warn"):
        return FindingAutoFixPlan(
            finding_id=rid,
            action_title=L("C: Disk Alanını Otomatik Temizle ve Yer Aç", "Auto-Free C: Drive Disk Space"),
            steps=(
                L("C: diskindeki tüm geçici dosyalar, tarayıcı/GPU önbellekleri, hata raporları ve çökme dökümleri otomatik temizlenecek.", "All C: temp files, browser/GPU caches, error reports, and crash dumps will be cleaned automatically."),
                L("Temizlenen tüm dosyalar Geri Alma Kasasına yedeklenir; çerezler ve kişisel belgeler korunur.", "Cleaned items are backed up to the Undo Vault; cookies and personal documents are protected."),
            ),
            safety_note=L("✓ %100 Geri Alınabilir: Disk Temizleme sekmesinden geri alabilir veya alanı kalıcı boşaltabilirsiniz.", "✓ 100% Reversible: Undo anytime or permanently purge from Disk Cleanup."),
        )

    if rid == "villain_defender_off":
        return FindingAutoFixPlan(
            finding_id=rid,
            action_title=L("Windows Defender Gerçek Zamanlı Korumayı Otomatik Aç", "Auto-Enable Windows Defender Real-Time Protection"),
            steps=(
                L("Windows Defender Gerçek Zamanlı Koruma (Real-Time Protection) PowerShell üzerinden otomatik etkinleştirilecek.", "Windows Defender Real-Time Protection will be automatically enabled via PowerShell."),
                L("Yönetici onayı gerekirse doğrulama için Windows Güvenliği ekranı açılacak.", "If elevation is required, Windows Security will open to confirm."),
            ),
            safety_note=L("✓ Sistem Güvenliği: Bilgisayarınızı zararlı yazılımlara karşı koruma altına alır.", "✓ System Security: Restores built-in Windows real-time malware protection."),
        )

    if rid in ("villain_os_eol", "find_uptime"):
        return FindingAutoFixPlan(
            finding_id=rid,
            action_title=L("Windows Güncelleme Taramasını & Sistem Yenilemeyi Başlat", "Trigger Windows Update Check & System Refresh"),
            steps=(
                L("Windows Update arka plan güncelleme taraması (UsoClient StartScan) otomatik tetiklenecek.", "Windows Update background scan (UsoClient StartScan) will be triggered automatically."),
                L("Eski geçici dosyalar (%TEMP%) ve hata günlükleri geri alma kasasına yedeklenerek temizlenecek.", "Stale temp files (%TEMP%) and error logs will be cleaned into the Undo Vault."),
            ),
            safety_note=L("✓ Güvenli: Bilgisayarınız otomatik yeniden başlatılmaz; kontrol sizde kalır.", "✓ Safe: Your PC will NOT be auto-restarted without your permission."),
        )

    if rid == "find_dev_disk_hogs":
        return FindingAutoFixPlan(
            finding_id=rid,
            action_title=L("Geliştirici Paket Önbelleklerini Otomatik Temizle", "Auto-Clean Developer Package Caches"),
            steps=(
                L("C: diskindeki Python (pip, uv), Node.js (npm) ve Yarn paket önbellekleri otomatik temizlenecek.", "Python (pip, uv), Node.js (npm), and Yarn package caches on C: will be cleaned automatically."),
                L("Yerel AI modellerinize (Ollama, Hugging Face, LM Studio) ve WSL2 disklerinize KESİNLİKLE dokunulmaz.", "Local AI models (Ollama, Hugging Face, LM Studio) and WSL2 disks are NEVER touched."),
            ),
            safety_note=L("✓ %100 Geri Alınabilir: Temizlenen paket önbellekleri Geri Alma Kasasına yedeklenir.", "✓ 100% Reversible: Cleaned package caches are stored in the Undo Vault."),
        )

    return FindingAutoFixPlan(
        finding_id=rid,
        action_title=L("Otomatik Sistem İyileştirmesini Uygula", "Apply Automatic System Optimization"),
        steps=(
            L("Mevcut Windows ayarlarının otomatik yedeği (snapshot) alınacak.", "An automatic snapshot of current Windows settings will be saved."),
            L("Geçici önbellek temizliği ve arka plan bellek optimizasyonu otomatik çalıştırılacak.", "Temp cache cleanup and background memory optimization will run automatically."),
        ),
        safety_note=L("✓ %100 Geri Alınabilir: Yedek & Geri Al merkezinden tek tıkla geri alınabilir.", "✓ 100% Reversible: Restore anytime from Backup & Revert."),
    )


def execute_finding_auto_fix(
    finding: DiagnosticFinding,
    scan_result: Optional[ScanResult],
) -> Tuple[bool, str]:
    """Kullanıcı pop-up onayını verdikten sonra bulgu için gereken gerçek işlemi otomatik uygular."""
    rid = finding.rec_id

    try:
        # 1) Önbellek & Disk Alanı Temizleme
        if rid in ("find_junk", "find_disk_low", "find_disk_warn") or finding.action_type == "clean_cache":
            items = [it for it in scan_c_drive_cleanup_items() if not it.is_cookie]
            bk, moved, freed, skipped = clean_disk_items_reversible(
                items,
                label=L(f"Otomatik Düzeltme: {finding.title[:36]}", f"Auto-Fix: {finding.title[:36]}"),
            )
            if moved > 0:
                return True, L(
                    f"✓ {moved:,} önbellek/geçici dosya ({format_bytes(freed)}) otomatik temizlendi (Geri Alınabilir).",
                    f"✓ Auto-cleaned {moved:,} cache/temp files ({format_bytes(freed)} • 1-Click Reversible).",
                )
            return True, L(
                "✓ Geçici klasörler zaten temiz (kilitli sistem dosyaları korundu).",
                "✓ Temp folders are already clean (in-use files skipped safely).",
            )

        # 2) Güvenli Yinelenen Dosyalar -> Geri Dönüşüm Kutusu
        if rid == "find_duplicates" or finding.action_type == "goto_duplicates":
            safe_paths: List[str] = []
            if scan_result:
                for g in scan_result.duplicate_groups:
                    adv = analyze_duplicate_safety(g)
                    if adv.risk_level == "safe":
                        for c in g.copies:
                            safe_paths.append(c.path)
            if not safe_paths:
                return True, L(
                    "Otomatik silinecek tamamen güvenli kopya bulunmadı (hassas dosyalar korundu).",
                    "No completely safe duplicates left to auto-recycle (sensitive files protected).",
                )
            moved, freed, failed = send_to_recycle_bin(safe_paths)
            moved_paths = [p for p in safe_paths if p not in set(failed)]
            if moved_paths:
                log_recycled_files(moved_paths, freed, source_label=L("Otomatik Kopya Temizliği", "Auto Duplicate Cleanup"))
            return True, L(
                f"✓ {moved} güvenli yinelenen dosya ({format_bytes(freed)}) Geri Dönüşüm Kutusuna taşındı.",
                f"✓ Moved {moved} safe duplicate files ({format_bytes(freed)}) to the Recycle Bin.",
            )

        # 3) İndirilenler'deki Eski / Kurulu Kurulum/Arşivler -> Geri Dönüşüm Kutusu (Yeni/Proje dosyaları korunur)
        if rid == "find_large_dl" or finding.action_type == "open_downloads":
            all_dl = analyze_downloads_lifecycle(min_size_mb=15.0)
            rec_dl = [it for it in all_dl if it.default_selected and not it.protected]
            paths = [it.path for it in rec_dl]
            if not paths:
                return True, L(
                    "İndirilenler'de otomatik temizlenecek eski/kurulu dosya yok (yeni ve proje dosyaları korundu).",
                    "No old/installed downloads to clean (recent and project files protected).",
                )
            moved, freed, failed = send_to_recycle_bin(paths)
            moved_paths = [p for p in paths if p not in set(failed)]
            if moved_paths:
                log_recycled_files(moved_paths, freed, source_label=L("İndirilenler Yaşam Döngüsü Temizliği", "Downloads Lifecycle Cleanup"))
            return True, L(
                f"✓ {moved} eski/kurulu indirme dosyası ({format_bytes(freed)}) Geri Dönüşüm Kutusuna taşındı.",
                f"✓ Moved {moved} old/installed download files ({format_bytes(freed)}) to Recycle Bin.",
            )

        # 4) Başlangıç Uygulamalarını Otomatik Devre Dışı Bırak + Yedekle
        if rid == "find_startup" or (finding.action_type == "open_startup" and rid != "villain_webview_cluster"):
            entries = _get_disableable_hkcu_startup_entries()
            if not entries or winreg is None:
                return True, L(
                    "Sistem dışı kaldırılabilir kullanıcı başlangıç kaydı bulunamadı (kritik sürücüler korundu).",
                    "No non-essential user startup entries found (critical drivers protected).",
                )
            before_state = capture_windows_settings_state()
            disabled_map: Dict[str, str] = {}
            with winreg.OpenKey(
                winreg.HKEY_CURRENT_USER,
                r"Software\Microsoft\Windows\CurrentVersion\Run",
                0,
                winreg.KEY_SET_VALUE,
            ) as rk:
                for name, val in entries:
                    try:
                        winreg.DeleteValue(rk, name)
                        disabled_map[name] = val
                    except OSError:
                        continue
            if disabled_map:
                before_state["disabled_startup_run"] = disabled_map
                create_backup_snapshot(
                    label=L(f"🚀 Başlangıç Optimizasyonu ({len(disabled_map)} öğe)", f"🚀 Startup Optimization ({len(disabled_map)} apps)"),
                    capsule_id="auto_fix",
                    before_state=before_state,
                    changes_summary=[
                        L(f"{len(disabled_map)} başlangıç uygulaması kapatıldı: {', '.join(list(disabled_map)[:4])}", f"Disabled {len(disabled_map)} startup apps: {', '.join(list(disabled_map)[:4])}")
                    ],
                )
                return True, L(
                    f"✓ {len(disabled_map)} gereksiz başlangıç uygulaması kapatıldı ve snapshot'a yedeklendi (1-Tık Geri Alınabilir).",
                    f"✓ Disabled {len(disabled_map)} non-essential startup apps & saved restore snapshot (1-Click Reversible).",
                )
            return False, L("Başlangıç kayıtları değiştirilemedi (yetki gerekebilir).", "Could not modify startup entries.")

        # 5) OEM Yardımcı Yazılım Kümesi
        if rid == "villain_oem_bloat":
            trimmed, stopped, freed_mb = _optimize_background_processes(_OEM_HELPER_KEYWORDS)
            return True, L(
                f"✓ {trimmed} OEM yardımcı süreci hafifletildi ve {freed_mb:.0f} MB RAM serbest bırakıldı.",
                f"✓ Throttled {trimmed} OEM helper process(es) and reclaimed {freed_mb:.0f} MB RAM.",
            )

        # 6) WebView2 / Widgets / Phone Link Kümesi
        if rid == "villain_webview_cluster":
            before_state = capture_windows_settings_state()
            if winreg is not None:
                before_state["widgets_da"] = int(
                    read_hkcu_dword(
                        r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
                        "TaskbarDa",
                        default=1,
                    )
                    or 0
                )
                ok_w, err_w = _write_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
                    "TaskbarDa",
                    0,
                )
                if not ok_w:
                    _log.warning("Widgets TaskbarDa kapatılamadı: %s", err_w)
            trimmed, stopped, freed_mb = _optimize_background_processes(
                _WEBVIEW_HELPER_KEYWORDS,
                safe_terminate_keywords=("widgetservice", "widgets.exe", "crossdeviceservice"),
            )
            create_backup_snapshot(
                label=L("⚡ WebView2 & Widgets Hafifletme", "⚡ WebView2 & Widgets Trim"),
                capsule_id="auto_fix",
                before_state=before_state,
                changes_summary=[
                    L(f"{stopped} boşta yardımcı durduruldu, {trimmed} süreç sıkıştırıldı, {freed_mb:.0f} MB RAM açıldı", f"Stopped {stopped} idle helpers, trimmed {trimmed} procs, freed {freed_mb:.0f} MB RAM")
                ],
            )
            return True, L(
                f"✓ {stopped} Widgets/Phone Link yardımcısı durduruldu, {trimmed} WebView2 süreci sıkıştırıldı ({freed_mb:.0f} MB RAM açıldı • Geri Alınabilir).",
                f"✓ Stopped {stopped} Widgets/Phone Link helpers, trimmed {trimmed} WebView2 processes ({freed_mb:.0f} MB RAM freed • Reversible).",
            )

        # 7) Yüksek RAM / Copilot Host / Search / OneDrive / Deneme AV / Servis Yükü
        if rid in ("find_ram_high", "find_ram_cap", "villain_copilot_host", "villain_onedrive", "villain_wsearch", "villain_trial_av", "villain_services_high"):
            kw_map = {
                "villain_copilot_host": ("workloadssessionhost",),
                "villain_onedrive": ("onedrive",),
                "villain_wsearch": ("searchindexer", "searchprotocolhost"),
                "villain_trial_av": ("mcafee", "norton", "avast", "avg", "ccleaner", "iobit"),
            }
            kws = kw_map.get(rid, ())
            trimmed, _, freed_mb = _optimize_background_processes(kws, trim_all_non_critical=(not kws))
            temp_items = [it for it in scan_c_drive_cleanup_items() if it.item_id in ("temp_user", "wer_user")]
            _, moved, freed_b, _ = clean_disk_items_reversible(temp_items, label=L("RAM & Temp Hafifletme", "RAM & Temp Trim"))
            return True, L(
                f"✓ {trimmed} arka plan süreci optimize edildi ({freed_mb:.0f} MB RAM açıldı, {format_bytes(freed_b)} temp yedeklenerek temizlendi).",
                f"✓ Optimized {trimmed} background processes ({freed_mb:.0f} MB RAM freed, {format_bytes(freed_b)} temp cleaned reversibly).",
            )

        # 8) Windows Defender Gerçek Zamanlı Koruma
        if rid == "villain_defender_off":
            def_warn = ""
            if sys.platform.startswith("win"):
                ok_def, _, err_def = run_hidden_command(
                    ["powershell", "-NoProfile", "-Command", "Set-MpPreference -DisableRealtimeMonitoring $false"],
                    timeout=12.0,
                )
                if not ok_def and err_def:
                    def_warn = L(
                        " (Not: Yönetici yetkisi gerekebilir — açılan Windows Güvenliği penceresinden onaylayın)",
                        " (Note: Admin rights may be required — confirm in the opened Windows Security window)",
                    )
                try:
                    os.startfile("windowsdefender:")
                except Exception as exc:
                    _log.warning("Windows Güvenliği açılamadı: %s", exc)
            return True, L(
                f"✓ Windows Defender etkinleştirme komutu gönderildi ve Windows Güvenliği doğrulama için açıldı.{def_warn}",
                f"✓ Sent Windows Defender enable command and opened Windows Security to verify.{def_warn}",
            )

        # 9) Windows Güncelleme / Uzun Çalışma Süresi
        if rid in ("villain_os_eol", "find_uptime"):
            if sys.platform.startswith("win"):
                try:
                    subprocess.Popen(
                        ["UsoClient", "StartScan"],
                        stdout=subprocess.DEVNULL,
                        stderr=subprocess.DEVNULL,
                        startupinfo=hidden_startupinfo(),
                        creationflags=subprocess.CREATE_NO_WINDOW,
                    )
                except Exception as exc:
                    _log.warning("UsoClient StartScan başlatılamadı: %s", exc)
            temp_items = [it for it in scan_c_drive_cleanup_items() if it.item_id in ("temp_user", "wer_user")]
            _, moved, freed_b, _ = clean_disk_items_reversible(temp_items, label=L("Sistem Yenileme Temizliği", "System Refresh Cleanup"))
            return True, L(
                f"✓ Windows Update taraması arka planda başlatıldı ve {format_bytes(freed_b)} geçici dosya temizlendi.",
                f"✓ Triggered background Windows Update scan and cleaned {format_bytes(freed_b)} temp files.",
            )

        # 10) Geliştirici Paket Önbellekleri
        if rid == "find_dev_disk_hogs":
            dev_items = [
                it for it in scan_c_drive_cleanup_items()
                if it.item_id in ("cache_pip", "cache_uv", "cache_npm", "cache_npm_local", "cache_yarn")
            ]
            _, moved, freed_b, _ = clean_disk_items_reversible(dev_items, label=L("Geliştirici Önbellek Temizliği", "Dev Cache Cleanup"))
            return True, L(
                f"✓ {moved:,} geliştirici paket önbellek dosyası ({format_bytes(freed_b)}) temizlendi (AI modelleri korundu • Geri Alınabilir).",
                f"✓ Cleaned {moved:,} developer cache files ({format_bytes(freed_b)} • AI models protected • Reversible).",
            )

        # Varsayılan güvenli optimizasyon
        trimmed, _, freed_mb = _optimize_background_processes((), trim_all_non_critical=True)
        return True, L(
            f"✓ Otomatik iyileştirme uygulandı ({trimmed} süreç optimize edildi, {freed_mb:.0f} MB RAM rahatlatıldı).",
            f"✓ Automatic optimization applied ({trimmed} processes optimized, {freed_mb:.0f} MB RAM relieved).",
        )
    except Exception as exc:
        return False, L(f"Otomatik uygulama sırasında hata: {exc}", f"Auto-fix error: {exc}")


# ======================================================================
# Arka Plan Otomatik Kapsül İzleyici & Kapanışta Güvenli Geri Dönüş
# ======================================================================
class AutoCapsuleWatcher:
    """Aktif süreçleri hafifçe izleyip eşleşen uygulama açıldığında kapsül önerir/çalıştırır;
    tetikleyen uygulama kapandığında çakışma ve manuel müdahale kontrolleriyle otomatik geri yükler."""

    def __init__(
        self,
        get_scan_result: Callable[[], Optional[ScanResult]],
        get_custom_apps: Callable[[], Sequence[str]],
        on_event: Optional[Callable[[Dict[str, Any]], None]] = None,
        on_capsule_state_change: Optional[Callable[[str], None]] = None,
        poll_interval_sec: float = 60.0,
    ) -> None:
        self._lock = threading.RLock()
        self._get_scan_result = get_scan_result
        self._get_custom_apps = get_custom_apps
        self._on_event = on_event
        self._on_capsule_state_change = on_capsule_state_change
        self.poll_interval_sec = max(1.0, float(poll_interval_sec))

        saved = load_settings()
        self.enabled: bool = bool(saved.get("auto_capsule_enabled", True))
        raw_mode = str(saved.get("auto_capsule_mode", AUTO_CAPSULE_MODE_SUGGEST)).strip().lower()
        self.mode: str = raw_mode if raw_mode in (AUTO_CAPSULE_MODE_AUTO, AUTO_CAPSULE_MODE_SUGGEST) else AUTO_CAPSULE_MODE_SUGGEST
        self.revert_enabled: bool = bool(saved.get("auto_capsule_revert_enabled", True))
        self.cooldown_sec: int = max(15, min(600, int(saved.get("auto_capsule_cooldown_sec", 60))))
        self.revert_delay_sec: int = max(5, min(120, int(saved.get("auto_capsule_revert_delay_sec", 12))))

        # Kalıcı kayıtlı son otomatik snapshot durumunu geri yükle (yeniden açılışta geri dönüş kaybolmasın!)
        self.active_snapshot_id: str = str(saved.get("auto_capsule_active_snapshot_id", "")).strip()
        self.trigger_app: str = str(saved.get("auto_capsule_trigger_app", "")).strip()
        self.triggered_capsule_id: str = str(saved.get("auto_capsule_triggered_id", "")).strip()
        self.manual_override: bool = bool(saved.get("auto_capsule_manual_override", False))
        self.last_triggered_wall: float = float(saved.get("auto_capsule_last_triggered_at", 0.0))

        # Yedek zaten geri alınmış veya silinmişse aktif takip alanını temizle
        if self.active_snapshot_id:
            snap = get_backup_snapshot(self.active_snapshot_id)
            if snap is None or snap.reverted:
                self.active_snapshot_id = ""
                self.trigger_app = ""
                self.triggered_capsule_id = ""
                self._persist_state()

        self._last_trigger_mono: Optional[float] = None
        self._last_suggest_mono: Dict[str, float] = {}
        self._active_suggested_apps: Dict[str, str] = {}
        self._missing_since_mono: Optional[float] = None
        self._last_event: Optional[Dict[str, Any]] = None
        self._stop_evt = threading.Event()
        self._thread: Optional[threading.Thread] = None

    def _persist_state(self) -> None:
        save_settings(
            {
                "auto_capsule_enabled": self.enabled,
                "auto_capsule_mode": self.mode,
                "auto_capsule_revert_enabled": self.revert_enabled,
                "auto_capsule_cooldown_sec": self.cooldown_sec,
                "auto_capsule_revert_delay_sec": self.revert_delay_sec,
                "auto_capsule_active_snapshot_id": self.active_snapshot_id,
                "auto_capsule_trigger_app": self.trigger_app,
                "auto_capsule_triggered_id": self.triggered_capsule_id,
                "auto_capsule_manual_override": self.manual_override,
                "auto_capsule_last_triggered_at": self.last_triggered_wall,
            }
        )

    def _capsule_title(self, cid: str) -> str:
        titles = {
            CAPSULE_GAMING: L("Oyun Kapsülü", "Gaming Capsule"),
            CAPSULE_BALANCED: L("Dengeli / Günlük Kapsül", "Balanced / Daily Capsule"),
            CAPSULE_EDITING: L("Kurgu & Tasarım Kapsülü", "Editing Capsule"),
            CAPSULE_WORKSTATION: L("İş İstasyonu Kapsülü", "Workstation Capsule"),
            CAPSULE_CUSTOM: L("Özel Uygulamalar Kapsülü", "Custom Apps Capsule"),
        }
        return titles.get(cid, cid)

    def _emit(self, event: Dict[str, Any]) -> Dict[str, Any]:
        if str(event.get("event_type", "")) != "suggestion_expired":
            self._last_event = event
        if self._on_event is not None:
            try:
                self._on_event(event)
            except Exception as exc:
                _log.warning("AutoCapsuleWatcher olay bildirimi hatası: %s", exc)
        return event

    def get_status(self) -> Dict[str, Any]:
        with self._lock:
            return {
                "enabled": self.enabled,
                "mode": self.mode,
                "revert_enabled": self.revert_enabled,
                "cooldown_sec": self.cooldown_sec,
                "revert_delay_sec": self.revert_delay_sec,
                "active_snapshot_id": self.active_snapshot_id,
                "trigger_app": self.trigger_app,
                "triggered_capsule_id": self.triggered_capsule_id,
                "manual_override": self.manual_override,
                "last_event": self._last_event,
            }

    def update_config(
        self,
        *,
        enabled: Optional[bool] = None,
        mode: Optional[str] = None,
        revert_enabled: Optional[bool] = None,
        cooldown_sec: Optional[int] = None,
        revert_delay_sec: Optional[int] = None,
    ) -> Dict[str, Any]:
        with self._lock:
            if enabled is not None:
                self.enabled = bool(enabled)
            if mode is not None:
                m = str(mode).strip().lower()
                if m in (AUTO_CAPSULE_MODE_AUTO, AUTO_CAPSULE_MODE_SUGGEST):
                    self.mode = m
            if revert_enabled is not None:
                self.revert_enabled = bool(revert_enabled)
            if cooldown_sec is not None:
                self.cooldown_sec = max(15, min(600, int(cooldown_sec)))
            if revert_delay_sec is not None:
                self.revert_delay_sec = max(5, min(120, int(revert_delay_sec)))
            # Kullanıcı ayarı açıp kapattığında manuel çakışma kilidini sıfırla
            if enabled is True:
                self.manual_override = False
            self._persist_state()
            return self.get_status()

    def notify_manual_override(self, capsule_id: str) -> None:
        """Kullanıcı manuel kapsül başlattığında otomatik geri dönüşün manuel ayarın üzerine yazmasını engeller."""
        with self._lock:
            self.manual_override = True
            self.active_snapshot_id = ""
            self.trigger_app = ""
            self.triggered_capsule_id = ""
            self._missing_since_mono = None
            self._active_suggested_apps.clear()
            self._last_trigger_mono = time.monotonic()
            self._persist_state()
            _log.info("Manuel kapsül müdahalesi kaydedildi (%s) — otomatik geri dönüş devredışı bırakıldı.", capsule_id)

    def notify_manual_revert(self, snapshot_id: str) -> None:
        """Kullanıcı yedeği manuel geri aldığında aktif otomatik izleme kaydını temizler."""
        with self._lock:
            if not snapshot_id or snapshot_id == self.active_snapshot_id:
                self.active_snapshot_id = ""
                self.trigger_app = ""
                self.triggered_capsule_id = ""
                self._missing_since_mono = None
            self.manual_override = False
            self._last_trigger_mono = time.monotonic()
            self._persist_state()

    def revert_active_now(self) -> Tuple[bool, str]:
        """Aktif otomatik tetiklenen kapsülü anında güvenli şekilde geri yükler."""
        with self._lock:
            sid = self.active_snapshot_id
            trig = self.trigger_app
            cid = self.triggered_capsule_id
            if not sid:
                return False, L("Geri alınacak aktif otomatik kapsül bulunmuyor.", "No active auto-triggered capsule to revert.")
            snap = get_backup_snapshot(sid)
            if snap is None or snap.reverted:
                self.active_snapshot_id = ""
                self.trigger_app = ""
                self.triggered_capsule_id = ""
                self._persist_state()
                return False, L("Bu otomatik yedek zaten geri alınmış.", "This auto-snapshot was already reverted.")
            ok, msg = restore_backup_snapshot(sid)
            self.active_snapshot_id = ""
            self.trigger_app = ""
            self.triggered_capsule_id = ""
            self._missing_since_mono = None
            self._active_suggested_apps.clear()
            self._last_trigger_mono = time.monotonic()
            self._persist_state()
            if ok and self._on_capsule_state_change is not None:
                try:
                    self._on_capsule_state_change("")
                except Exception:
                    pass
            _log.info("Otomatik kapsül geri yüklendi (%s / %s): ok=%s", cid, trig, ok)
            return ok, msg

    def evaluate_processes(
        self,
        running_names: Sequence[str],
        now: Optional[float] = None,
    ) -> Optional[Dict[str, Any]]:
        """Tek bir süreç listesi anlık görüntüsünü değerlendirir (test dostu çekirdek mantık)."""
        ts = time.monotonic() if now is None else float(now)
        with self._lock:
            norm_running = {_normalize_proc_token(n) for n in running_names if str(n).strip()}
            # Önceden öneri çıkarılmış uygulama kapandıysa eski öneriyi anında temizle
            if self._active_suggested_apps:
                expired_exes = [exe for exe in list(self._active_suggested_apps.keys()) if exe not in norm_running]
                for old_exe in expired_exes:
                    old_cid = self._active_suggested_apps.pop(old_exe, "")
                    self._emit(
                        {
                            "event_type": "suggestion_expired",
                            "ok": True,
                            "capsule_id": old_cid,
                            "trigger_app": old_exe,
                            "snapshot_id": "",
                            "title": "",
                            "message": "",
                        }
                    )
            custom_apps = list(self._get_custom_apps() or ())
            extra_map = load_settings().get("auto_capsule_custom_map")
            extra = extra_map if isinstance(extra_map, dict) else None
            detected = detect_active_capsule_trigger(list(norm_running), custom_apps=custom_apps, extra_map=extra)

            # 1) Aktif otomatik kapsül varsa: tetikleyen uygulama hâlâ çalışıyor mu kontrol et
            if self.active_snapshot_id:
                still_running = (
                    (self.trigger_app and self.trigger_app in norm_running)
                    or (detected is not None and detected[0] == self.triggered_capsule_id)
                )
                if still_running:
                    self._missing_since_mono = None
                    return None

                # Tetikleyen uygulama kapandı — bekleme (settle) süresi dolunca güvenli geri yükle
                if self._missing_since_mono is None:
                    self._missing_since_mono = ts
                    return None

                if (ts - self._missing_since_mono) < self.revert_delay_sec:
                    return None

                sid = self.active_snapshot_id
                trig = self.trigger_app
                cid = self.triggered_capsule_id

                # Manuel müdahale varsa veya kullanıcı geri dönüşü kapattıysa üzerine yazma!
                if self.manual_override or not self.revert_enabled:
                    self.active_snapshot_id = ""
                    self.trigger_app = ""
                    self.triggered_capsule_id = ""
                    self._missing_since_mono = None
                    self._persist_state()
                    return None

                snap = get_backup_snapshot(sid)
                if snap is None or snap.reverted:
                    self.active_snapshot_id = ""
                    self.trigger_app = ""
                    self.triggered_capsule_id = ""
                    self._missing_since_mono = None
                    self._persist_state()
                    return None

                ok, rmsg = restore_backup_snapshot(sid)
                self.active_snapshot_id = ""
                self.trigger_app = ""
                self.triggered_capsule_id = ""
                self._missing_since_mono = None
                self._last_trigger_mono = ts
                self._persist_state()
                if ok and self._on_capsule_state_change is not None:
                    try:
                        self._on_capsule_state_change("")
                    except Exception:
                        pass
                _log.info("Auto-Revert tamamlandı (tetikleyen %s kapandı, snapshot=%s): ok=%s", trig, sid, ok)
                return self._emit(
                    {
                        "event_type": "auto_reverted",
                        "ok": ok,
                        "capsule_id": cid,
                        "trigger_app": trig,
                        "snapshot_id": sid,
                        "title": L("Otomatik Geri Dönüş Tamamlandı", "Auto-Revert Complete"),
                        "message": L(
                            f"{trig} kapandı — {self._capsule_title(cid)} ayarları otomatik olarak eski haline döndürüldü.",
                            f"{trig} exited — {self._capsule_title(cid)} settings were automatically reverted.",
                        ) if ok else rmsg,
                    }
                )

            # 2) Aktif otomatik kapsül yok: kapalıysa veya eşleşen uygulama yoksa çık
            if not self.enabled:
                return None

            if detected is None:
                # Eşleşen uygulama tamamen kapandığında önceki manuel kilidi temizle ki sonraki açılış algılansın
                if self.manual_override and (
                    self._last_trigger_mono is None or (ts - self._last_trigger_mono) >= self.cooldown_sec
                ):
                    self.manual_override = False
                    self._persist_state()
                return None

            cid, exe_name = detected

            # Manuel kapsül müdahalesi aktifken kullanıcı ayarının üzerine yazma
            if self.manual_override:
                return None

            # Cooldown koruması (çakışmaları ve ardışık tetiklemeleri önler)
            if self._last_trigger_mono is not None and (ts - self._last_trigger_mono) < self.cooldown_sec:
                return None

            # ÖNERİ MODU (suggest): Ayarları değiştirmeden kullanıcıya tek tıkla başlatma bildirimi sunar
            if self.mode == AUTO_CAPSULE_MODE_SUGGEST:
                s_key = f"{cid}:{exe_name}"
                last_s = self._last_suggest_mono.get(s_key)
                if last_s is not None and (ts - last_s) < max(self.cooldown_sec, 180):
                    return None
                self._last_suggest_mono[s_key] = ts
                self._active_suggested_apps[exe_name] = cid
                _log.info("Kapsül önerisi üretildi: %s (uygulama: %s)", cid, exe_name)
                return self._emit(
                    {
                        "event_type": "capsule_suggested",
                        "ok": True,
                        "capsule_id": cid,
                        "trigger_app": exe_name,
                        "snapshot_id": "",
                        "title": L(f"{self._capsule_title(cid)} Önerisi", f"{self._capsule_title(cid)} Suggested"),
                        "message": L(
                            f"{exe_name} algılandı! Tek tıkla {self._capsule_title(cid)} modunu otomatik yedekle başlatabilirsin.",
                            f"Detected {exe_name}! Launch {self._capsule_title(cid)} in 1 click with an automatic snapshot.",
                        ),
                    }
                )

            # OTOMATİK MOD (auto): Kapsülü otomatik çalıştır, snapshot'ı kaydet ve kapanışta geri dönüşe bağla
            scan_res = self._get_scan_result()
            run_res = run_capsule(
                cid,
                scan_res,
                custom_apps=custom_apps if cid == CAPSULE_CUSTOM else None,
                trigger_app=exe_name,
                is_auto_trigger=True,
            )
            self.active_snapshot_id = run_res.snapshot.snapshot_id
            self.trigger_app = exe_name
            self.triggered_capsule_id = cid
            self.last_triggered_wall = time.time()
            self._last_trigger_mono = ts
            self._missing_since_mono = None
            self._persist_state()
            if self._on_capsule_state_change is not None:
                try:
                    self._on_capsule_state_change(cid)
                except Exception:
                    pass
            return self._emit(
                {
                    "event_type": "auto_triggered",
                    "ok": run_res.ok,
                    "capsule_id": cid,
                    "trigger_app": exe_name,
                    "snapshot_id": run_res.snapshot.snapshot_id,
                    "title": L(f"🤖 {self._capsule_title(cid)} Aktif", f"🤖 {self._capsule_title(cid)} Active"),
                    "message": L(
                        f"{exe_name} açıldığı için {self._capsule_title(cid)} otomatik uygulandı. Uygulama kapandığında ayarlar eski haline dönecek.",
                        f"Auto-applied {self._capsule_title(cid)} for {exe_name}. Settings will safely revert when it exits.",
                    ),
                }
            )

    def start(self) -> None:
        if self._thread is not None and self._thread.is_alive():
            return
        self._stop_evt.clear()
        self._thread = threading.Thread(target=self._loop, name="CoreOptimizerAutoCapsule", daemon=True)
        self._thread.start()

    def stop(self) -> None:
        self._stop_evt.set()

    def _loop(self) -> None:
        while not self._stop_evt.wait(self.poll_interval_sec):
            try:
                names: List[str] = []
                for p in psutil.process_iter(["name"]):
                    try:
                        nm = str(p.info.get("name") or "").strip()
                        if nm:
                            names.append(nm)
                    except (psutil.NoSuchProcess, psutil.AccessDenied, psutil.ZombieProcess):
                        continue
                self.evaluate_processes(names)
            except Exception as exc:
                _log.debug("AutoCapsuleWatcher döngü hatası: %s", exc)
