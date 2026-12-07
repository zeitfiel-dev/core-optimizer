from __future__ import annotations

import ctypes
import hashlib
import json
import os
import platform
import re
import subprocess
import sys
import tempfile
import time
from collections import defaultdict
from dataclasses import dataclass
from datetime import date, datetime
from pathlib import Path
from typing import Any, Callable, Dict, List, Optional, Sequence, Tuple
from urllib.parse import quote_plus

import psutil

from i18n import L
from win_system_helpers import (
    get_logger,
    hidden_startupinfo,
    read_reg_str as _read_reg_str,
    run_hidden_output,
)

if sys.platform.startswith("win"):
    import winreg
else:
    winreg = None  # type: ignore[assignment]

_log = get_logger("scanner")


SKIP_DIR_NAMES = {
    ".git",
    ".hg",
    ".svn",
    "node_modules",
    "__pycache__",
    ".venv",
    "venv",
    "env",
    ".mypy_cache",
    ".pytest_cache",
    ".idea",
    ".vscode",
    "build",
    "dist",
    "appdata",
    "$recycle.bin",
    "system volume information",
    # Oyun save ve program veri klasörleri
    "my games",
    "saved games",
    "saves",
    "savegames",
    "save",
    "profiles",
    "rockstar games",
    "electronic arts",
    "ea games",
    "paradox interactive",
    "riot games",
    "league of legends",
    "valorant",
    "ubisoft",
    "ubisoft game launcher",
    "steam",
    "epic games",
    "cd projekt red",
    "larian studios",
    "blizzard",
    "battle.net",
    "overwatch",
    "call of duty",
    "euro truck simulator 2",
    "american truck simulator",
    "sports interactive",
    "football manager",
    "minecraft",
    "roblox",
    "gta v",
    "grand theft auto v",
    "witcher 3",
    "the witcher 3",
    "cyberpunk 2077",
    "adobe",
    "autodesk",
    "visual studio",
    "windowspowershell",
    "powershell",
    "iisexpress",
    "custom office templates",
    "onenote notebooks",
    "mods",
    "shader",
    "shaders",
    "cache",
    "caches",
    "crashdumps",
    "logs",
}

# Tam disk taramasında asla dokunulmayacak sistem / program / oyun kök klasörleri
DRIVE_SKIP_ROOT_DIRS = {
    "windows",
    "program files",
    "program files (x86)",
    "programdata",
    "perflogs",
    "recovery",
    "boot",
    "efi",
    "msocache",
    "intel",
    "amd",
    "nvidia",
    "windows.old",
    "$windows.~bt",
    "$windows.~ws",
    "$recycle.bin",
    "system volume information",
    "config.msi",
    "documents and settings",
    "onedrivetemp",
    "xboxgames",
    "windowsapps",
    "wpsystem",
    "wudownloadcache",
    "steamlibrary",
    "steam",
    "epic games",
    "riot games",
    "ea games",
    "ubisoft",
    "games",
}

# Kopya taramasında yalnızca gerçek kullanıcı dosyalarına odaklan (oyun save/config/program dosyalarını hariç tut)
USER_DUPLICATE_EXTENSIONS = {
    # Belgeler
    ".pdf", ".doc", ".docx", ".xls", ".xlsx", ".ppt", ".pptx", ".odt", ".ods", ".odp", ".rtf", ".txt", ".csv", ".epub",
    # Görseller
    ".jpg", ".jpeg", ".png", ".gif", ".bmp", ".webp", ".tiff", ".tif", ".svg", ".heic", ".psd", ".ai", ".raw", ".cr2", ".nef",
    # Video
    ".mp4", ".mkv", ".avi", ".mov", ".wmv", ".flv", ".webm", ".m4v", ".mpeg", ".mpg", ".3gp",
    # Ses
    ".mp3", ".wav", ".flac", ".aac", ".ogg", ".m4a", ".wma",
    # Arşivler ve Kurulum Dosyaları
    ".zip", ".rar", ".7z", ".tar", ".gz", ".iso", ".exe", ".msi", ".apk",
}


def format_bytes(num_bytes: int) -> str:
    if num_bytes < 1024:
        return f"{num_bytes} B"
    kb = num_bytes / 1024.0
    if kb < 1024:
        return f"{kb:.1f} KB"
    mb = kb / 1024.0
    if mb < 1024:
        return f"{mb:.1f} MB"
    gb = mb / 1024.0
    return f"{gb:.2f} GB"


@dataclass(frozen=True)
class JunkCategory:
    name: str
    path: str
    total_bytes: int
    file_count: int


@dataclass(frozen=True)
class DiskCleanupItem:
    item_id: str
    category: str
    name: str
    description: str
    path: str
    total_bytes: int
    file_count: int
    is_file_target: bool = False
    is_cookie: bool = False
    default_selected: bool = True
    glob_pattern: str = ""


@dataclass(frozen=True)
class DuplicateItem:
    item_id: str
    path: str
    size_bytes: int


@dataclass(frozen=True)
class DriveInfo:
    letter: str       # örn: "C:", "D:"
    mountpoint: str   # örn: "C:\\", "D:\\"
    total_gb: float
    free_gb: float
    used_pct: float
    is_system: bool


@dataclass(frozen=True)
class DuplicateGroup:
    group_id: str
    title: str
    match_percent: int
    original_path: str
    copies: Tuple[DuplicateItem, ...]
    drive: str = "C:"


@dataclass(frozen=True)
class SystemMetricData:
    key: str
    title: str
    value: str
    subtitle: str
    ratio: float


@dataclass(frozen=True)
class SystemSpecs:
    cpu_name: str
    ram_total: str
    gpu_name: str
    motherboard: str
    bios_version: str
    directx_version: str
    os_version: str


@dataclass(frozen=True)
class DiagnosticFinding:
    rec_id: str
    category: str  # "Fazlalık" | "Eksik" | "Durum"
    title: str
    impact: str  # "Yüksek" | "Orta" | "Düşük" | "İyi"
    description: str
    action_type: str = "none"
    target_path: Optional[str] = None


@dataclass(frozen=True)
class DevDiskHog:
    name: str
    path: str
    total_bytes: int
    category: str  # "AI Modelleri" | "Geliştirici Önbelleği" | "Sanal Disk" | "Proje Klasörü"
    hint: str
    report_only: bool = True


@dataclass(frozen=True)
class VillainClusterStatus:
    name: str
    category: str
    process_count: int
    ram_mb: float
    status: str  # "Temiz" | "Uyarı" | "Kritik"
    detail: str
    action_type: str = "none"


@dataclass(frozen=True)
class DevDiskItemStatus:
    name: str
    category: str
    path: str
    exists: bool
    total_bytes: int
    hint: str


@dataclass(frozen=True)
class DownloadLifecycleItem:
    item_id: str
    name: str
    path: str
    extension: str
    size_bytes: int
    size_human: str
    created_at: str
    modified_at: str
    age_days: int
    installed_match: str
    status_key: str  # "installed_old" | "stale_archive" | "installed_recent" | "aging_file" | "protected_project" | "recent_active"
    status_label: str
    priority_score: int
    protected: bool
    default_selected: bool
    recommendation: str


@dataclass(frozen=True)
class ScanResult:
    health_score: int
    junk_categories: Tuple[JunkCategory, ...]
    total_junk_bytes: int
    total_junk_files: int
    duplicate_groups: Tuple[DuplicateGroup, ...]
    total_duplicate_files: int
    total_duplicate_bytes: int
    metrics: Tuple[SystemMetricData, ...]
    findings: Tuple[DiagnosticFinding, ...]
    startup_items: Tuple[str, ...]
    top_ram_processes: Tuple[Tuple[str, float], ...]
    large_downloads_count: int
    large_downloads_bytes: int
    uptime_hours: float
    dev_disk_hogs: Tuple[DevDiskHog, ...] = ()
    running_services_count: int = 0
    defender_enabled: bool = True
    villain_count: int = 0
    downloads_lifecycle: Tuple[DownloadLifecycleItem, ...] = ()


ProgressCallback = Callable[[int, str, str], None]


def _scan_dir_size(root: Path, max_files: int = 8000) -> Tuple[int, int]:
    """Salt-okunur klasör boyutu ve dosya sayısı hesaplar."""
    total_bytes = 0
    file_count = 0
    if not root.exists() or not root.is_dir():
        return 0, 0

    stack = [root]
    while stack and file_count < max_files:
        current = stack.pop()
        try:
            with os.scandir(current) as it:
                for entry in it:
                    if file_count >= max_files:
                        break
                    try:
                        if entry.is_symlink():
                            continue
                        if entry.is_file(follow_symlinks=False):
                            total_bytes += entry.stat(follow_symlinks=False).st_size
                            file_count += 1
                        elif entry.is_dir(follow_symlinks=False):
                            stack.append(Path(entry.path))
                    except OSError:
                        continue
        except OSError:
            continue

    return total_bytes, file_count


def _partial_hash(path: Path, chunk_size: int = 65536) -> Optional[str]:
    try:
        size = path.stat().st_size
        h = hashlib.sha256()
        with path.open("rb") as f:
            h.update(f.read(chunk_size))
            if size > chunk_size * 2:
                f.seek(size - chunk_size)
                h.update(f.read(chunk_size))
        return h.hexdigest()
    except OSError:
        return None


def _full_hash(path: Path, chunk_size: int = 262144) -> Optional[str]:
    try:
        h = hashlib.sha256()
        with path.open("rb") as f:
            while True:
                chunk = f.read(chunk_size)
                if not chunk:
                    break
                h.update(chunk)
        return h.hexdigest()
    except OSError:
        return None


def _scan_dir_size_glob(path: Path, pattern: str, max_files: int = 8000) -> Tuple[int, int]:
    total_bytes = 0
    file_count = 0
    try:
        for fpath in path.glob(pattern):
            if file_count >= max_files:
                break
            try:
                if fpath.is_file() and not fpath.is_symlink():
                    total_bytes += fpath.stat().st_size
                    file_count += 1
            except OSError:
                continue
    except OSError:
        pass
    return total_bytes, file_count


def scan_c_drive_cleanup_items(
    on_path: Optional[Callable[[str, str, int, int], None]] = None,
) -> List[DiskCleanupItem]:
    """Yalnızca C: diskindeki çerezleri, tarayıcı önbelleklerini, geçici ve fazlalık dosyaları tarar.
    Belgelerim (Documents) ve oyun save dosyalarına asla dokunmaz."""
    sys_drive = os.environ.get("SystemDrive", "C:").upper().rstrip("\\")
    home = Path.home()
    local_app = Path(os.environ.get("LOCALAPPDATA", str(home / "AppData" / "Local")))
    roaming_app = Path(os.environ.get("APPDATA", str(home / "AppData" / "Roaming")))
    program_data = Path(os.environ.get("ProgramData", f"{sys_drive}\\ProgramData"))

    # (id, category, name, desc, path, is_file_target, is_cookie, glob_pattern)
    candidates: List[Tuple[str, str, str, str, Path, bool, bool, str]] = [
        # --- Geçici Dosyalar ---
        (
            "temp_user",
            L("Geçici Dosyalar", "Temp Files"),
            L("Kullanıcı Geçici Dosyaları (%TEMP%)", "User Temporary Files (%TEMP%)"),
            L("Uygulamaların bıraktığı geçici kurulum ve çalışma artıkları.", "Leftover installer and runtime temp files."),
            Path(tempfile.gettempdir()),
            False,
            False,
            "",
        ),
        (
            "temp_windows",
            L("Geçici Dosyalar", "Temp Files"),
            L("Windows Geçici Dosyaları (C:\\Windows\\Temp)", "Windows Temp Files (C:\\Windows\\Temp)"),
            L("Windows sistem işlemlerinden kalan geçici dosyalar.", "Temporary files left behind by Windows operations."),
            Path(f"{sys_drive}\\Windows\\Temp"),
            False,
            False,
            "",
        ),
        (
            "wer_user",
            L("Sistem & Günlük", "System & Logs"),
            L("Windows Hata Raporları (WER)", "Windows Error Reports (WER)"),
            L("Eski uygulama çökme ve teşhis raporları.", "Old application crash and diagnostic reports."),
            local_app / "Microsoft" / "Windows" / "WER",
            False,
            False,
            "",
        ),
        (
            "wer_sys",
            L("Sistem & Günlük", "System & Logs"),
            L("Sistem Hata Kuyruğu (ProgramData WER)", "System Error Queue (ProgramData WER)"),
            L("Arşivlenmiş Windows hata bildirim günlükleri.", "Archived Windows error report logs."),
            program_data / "Microsoft" / "Windows" / "WER" / "ReportQueue",
            False,
            False,
            "",
        ),
        (
            "crash_dumps",
            L("Sistem & Günlük", "System & Logs"),
            L("Uygulama Çökme Dökümleri (CrashDumps)", "Application Crash Dumps"),
            L("Kapanan uygulamalardan kalan büyük .dmp bellek dökümleri.", "Large .dmp memory dumps left by crashed apps."),
            local_app / "CrashDumps",
            False,
            False,
            "",
        ),
        # --- Tarayıcı Çerezleri ---
        (
            "cookies_chrome",
            L("Çerezler", "Cookies"),
            L("Google Chrome Çerezleri (Cookies)", "Google Chrome Cookies"),
            L("Site çerezleri ve izleme verileri (açık oturumlar kapanabilir • Geri alınabilir).", "Website cookies & trackers (may sign out sites • Reversible)."),
            local_app / "Google" / "Chrome" / "User Data" / "Default" / "Network" / "Cookies",
            True,
            True,
            "",
        ),
        (
            "cookies_edge",
            L("Çerezler", "Cookies"),
            L("Microsoft Edge Çerezleri (Cookies)", "Microsoft Edge Cookies"),
            L("Edge tarayıcı çerezleri (açık oturumlar kapanabilir • Geri alınabilir).", "Edge browser cookies (may sign out sites • Reversible)."),
            local_app / "Microsoft" / "Edge" / "User Data" / "Default" / "Network" / "Cookies",
            True,
            True,
            "",
        ),
        (
            "cookies_brave",
            L("Çerezler", "Cookies"),
            L("Brave Tarayıcı Çerezleri (Cookies)", "Brave Browser Cookies"),
            L("Brave çerez veritabanı (Geri alınabilir).", "Brave browser cookie database (Reversible)."),
            local_app / "BraveSoftware" / "Brave-Browser" / "User Data" / "Default" / "Network" / "Cookies",
            True,
            True,
            "",
        ),
        (
            "cookies_opera",
            L("Çerezler", "Cookies"),
            L("Opera / Opera GX Çerezleri", "Opera / Opera GX Cookies"),
            L("Opera çerez dosyaları (Geri alınabilir).", "Opera browser cookie files (Reversible)."),
            roaming_app / "Opera Software" / "Opera GX Stable" / "Network" / "Cookies",
            True,
            True,
            "",
        ),
        (
            "cookies_opera_std",
            L("Çerezler", "Cookies"),
            L("Opera Çerezleri (Standart)", "Opera Cookies (Standard)"),
            L("Opera standart sürüm çerezleri (Geri alınabilir).", "Opera standard edition cookies (Reversible)."),
            roaming_app / "Opera Software" / "Opera Stable" / "Network" / "Cookies",
            True,
            True,
            "",
        ),
        # --- Tarayıcı Önbellekleri ---
        (
            "cache_chrome",
            L("Tarayıcı Önbelleği", "Browser Cache"),
            L("Google Chrome Önbelleği", "Google Chrome Cache"),
            L("Web sayfası görselleri, betikler ve medya önbelleği.", "Cached web images, scripts, and media files."),
            local_app / "Google" / "Chrome" / "User Data" / "Default" / "Cache",
            False,
            False,
            "",
        ),
        (
            "codecache_chrome",
            L("Tarayıcı Önbelleği", "Browser Cache"),
            L("Google Chrome Kod Önbelleği (Code Cache)", "Google Chrome Code Cache"),
            L("Derlenmiş JavaScript/WASM tarayıcı önbelleği.", "Compiled JavaScript/WASM browser cache."),
            local_app / "Google" / "Chrome" / "User Data" / "Default" / "Code Cache",
            False,
            False,
            "",
        ),
        (
            "cache_edge",
            L("Tarayıcı Önbelleği", "Browser Cache"),
            L("Microsoft Edge Önbelleği", "Microsoft Edge Cache"),
            L("Edge web sayfası ve görsel önbelleği.", "Edge cached web pages and images."),
            local_app / "Microsoft" / "Edge" / "User Data" / "Default" / "Cache",
            False,
            False,
            "",
        ),
        (
            "codecache_edge",
            L("Tarayıcı Önbelleği", "Browser Cache"),
            L("Microsoft Edge Kod Önbelleği", "Microsoft Edge Code Cache"),
            L("Edge derlenmiş betik önbelleği.", "Edge compiled script cache."),
            local_app / "Microsoft" / "Edge" / "User Data" / "Default" / "Code Cache",
            False,
            False,
            "",
        ),
        (
            "cache_brave",
            L("Tarayıcı Önbelleği", "Browser Cache"),
            L("Brave Tarayıcı Önbelleği", "Brave Browser Cache"),
            L("Brave web önbelleği.", "Brave web cache."),
            local_app / "BraveSoftware" / "Brave-Browser" / "User Data" / "Default" / "Cache",
            False,
            False,
            "",
        ),
        (
            "cache_operagx",
            L("Tarayıcı Önbelleği", "Browser Cache"),
            L("Opera GX Önbelleği", "Opera GX Cache"),
            L("Opera GX tarayıcı önbelleği.", "Opera GX web cache."),
            local_app / "Opera Software" / "Opera GX Stable" / "Cache",
            False,
            False,
            "",
        ),
        (
            "cache_opera",
            L("Tarayıcı Önbelleği", "Browser Cache"),
            L("Opera Önbelleği", "Opera Cache"),
            L("Opera tarayıcı önbelleği.", "Opera web cache."),
            local_app / "Opera Software" / "Opera Stable" / "Cache",
            False,
            False,
            "",
        ),
        # --- Sistem & GPU / Uygulama Önbellekleri ---
        (
            "cache_d3d",
            L("GPU & Sistem Önbelleği", "GPU & System Cache"),
            L("DirectX Gölgelendirici Önbelleği (D3DSCache)", "DirectX Shader Cache (D3DSCache)"),
            L("Oyun ve grafik uygulamalarının oluşturduğu eski shader önbelleği.", "Old DirectX compiled shader cache files."),
            local_app / "D3DSCache",
            False,
            False,
            "",
        ),
        (
            "cache_nvidia_dx",
            L("GPU & Sistem Önbelleği", "GPU & System Cache"),
            L("NVIDIA DirectX Önbelleği (DXCache)", "NVIDIA DirectX Cache (DXCache)"),
            L("NVIDIA ekran kartı shader önbellekleri (gerektiğinde yeniden oluşur).", "NVIDIA shader caches (safely regenerated when needed)."),
            local_app / "NVIDIA" / "DXCache",
            False,
            False,
            "",
        ),
        (
            "cache_amd_dx",
            L("GPU & Sistem Önbelleği", "GPU & System Cache"),
            L("AMD DirectX Önbelleği (DxCache)", "AMD DirectX Cache (DxCache)"),
            L("AMD ekran kartı shader önbellekleri.", "AMD GPU shader cache files."),
            local_app / "AMD" / "DxCache",
            False,
            False,
            "",
        ),
        (
            "cache_thumbs",
            L("GPU & Sistem Önbelleği", "GPU & System Cache"),
            L("Windows Küçük Resim Önbelleği (Thumbnails)", "Windows Thumbnail Cache"),
            L("Dosya Gezgini önizleme önbellek dosyaları (thumbcache_*.db).", "Explorer preview cache files (thumbcache_*.db)."),
            local_app / "Microsoft" / "Windows" / "Explorer",
            False,
            False,
            "thumbcache_*.db",
        ),
        (
            "cache_discord",
            L("Uygulama Önbelleği", "App Cache"),
            L("Discord Medya Önbelleği", "Discord Media Cache"),
            L("Discord sohbet görsel ve video önbelleği.", "Discord cached chat images and clips."),
            roaming_app / "discord" / "Cache",
            False,
            False,
            "",
        ),
        (
            "cache_spotify",
            L("Uygulama Önbelleği", "App Cache"),
            L("Spotify Önbelleği", "Spotify Cache"),
            L("Spotify akış önbellek dosyaları.", "Spotify streaming cache files."),
            local_app / "Spotify" / "Storage",
            False,
            False,
            "",
        ),
        # --- Geliştirici Paket Önbellekleri ---
        (
            "cache_pip",
            L("Geliştirici Önbelleği", "Dev Cache"),
            L("Python pip Paket Önbelleği", "Python pip Package Cache"),
            L("Daha önce indirilmiş Python wheel/paket kopyaları.", "Previously downloaded Python pip wheels."),
            local_app / "pip" / "cache",
            False,
            False,
            "",
        ),
        (
            "cache_uv",
            L("Geliştirici Önbelleği", "Dev Cache"),
            L("Python uv Önbelleği", "Python uv Cache"),
            L("uv paket yöneticisi önbelleği.", "uv package manager cache."),
            local_app / "uv" / "cache",
            False,
            False,
            "",
        ),
        (
            "cache_npm",
            L("Geliştirici Önbelleği", "Dev Cache"),
            L("npm Paket Önbelleği", "npm Package Cache"),
            L("Node.js npm paket önbellek arşivi.", "Node.js npm cache archive."),
            roaming_app / "npm-cache",
            False,
            False,
            "",
        ),
        (
            "cache_npm_local",
            L("Geliştirici Önbelleği", "Dev Cache"),
            L("npm Önbelleği (Local)", "npm Cache (Local)"),
            L("Yerel AppData npm önbelleği.", "Local AppData npm cache."),
            local_app / "npm-cache",
            False,
            False,
            "",
        ),
        (
            "cache_yarn",
            L("Geliştirici Önbelleği", "Dev Cache"),
            L("Yarn Paket Önbelleği", "Yarn Package Cache"),
            L("Yarn paket önbelleği.", "Yarn package cache."),
            local_app / "Yarn" / "Cache",
            False,
            False,
            "",
        ),
    ]

    # Firefox profillerindeki çerez ve cache2 klasörlerini otomatik ekle
    ff_roaming = roaming_app / "Mozilla" / "Firefox" / "Profiles"
    if ff_roaming.exists() and ff_roaming.is_dir():
        try:
            for p_idx, prof in enumerate(ff_roaming.iterdir()):
                if prof.is_dir():
                    ck = prof / "cookies.sqlite"
                    if ck.exists():
                        candidates.append(
                            (
                                f"cookies_ff_{p_idx}",
                                L("Çerezler", "Cookies"),
                                L(f"Firefox Çerezleri ({prof.name[:16]})", f"Firefox Cookies ({prof.name[:16]})"),
                                L("Firefox tarayıcı çerezleri (Geri alınabilir).", "Firefox browser cookies (Reversible)."),
                                ck,
                                True,
                                True,
                                "",
                            )
                        )
        except OSError:
            pass

    ff_local = local_app / "Mozilla" / "Firefox" / "Profiles"
    if ff_local.exists() and ff_local.is_dir():
        try:
            for p_idx, prof in enumerate(ff_local.iterdir()):
                if prof.is_dir():
                    c2 = prof / "cache2"
                    if c2.exists():
                        candidates.append(
                            (
                                f"cache_ff_{p_idx}",
                                L("Tarayıcı Önbelleği", "Browser Cache"),
                                L(f"Firefox Önbelleği ({prof.name[:16]})", f"Firefox Cache ({prof.name[:16]})"),
                                L("Firefox web önbelleği.", "Firefox web cache."),
                                c2,
                                False,
                                False,
                                "",
                            )
                        )
        except OSError:
            pass

    results: List[DiskCleanupItem] = []
    seen_paths: set[str] = set()
    total = len(candidates)

    for idx, (cid, cat, name, desc, path, is_file_target, is_cookie, glob_pat) in enumerate(candidates, start=1):
        # Yalnızca C: (sistem diski) kapsamı
        p_str = str(path)
        if sys.platform.startswith("win") and len(p_str) >= 2 and p_str[1] == ":":
            if p_str[:2].upper() != sys_drive:
                continue

        norm = os.path.normcase(p_str + ("|" + glob_pat if glob_pat else ""))
        if norm in seen_paths:
            continue
        if on_path is not None:
            on_path(name, p_str, idx, total)

        if is_file_target:
            if path.exists() and path.is_file():
                seen_paths.add(norm)
                try:
                    sz = path.stat().st_size
                except OSError:
                    sz = 0
                if sz > 0:
                    results.append(
                        DiskCleanupItem(
                            item_id=cid,
                            category=cat,
                            name=name,
                            description=desc,
                            path=p_str,
                            total_bytes=sz,
                            file_count=1,
                            is_file_target=True,
                            is_cookie=is_cookie,
                            default_selected=True,
                            glob_pattern="",
                        )
                    )
        else:
            if path.exists() and path.is_dir():
                seen_paths.add(norm)
                if glob_pat:
                    size_b, count = _scan_dir_size_glob(path, glob_pat)
                else:
                    size_b, count = _scan_dir_size(path)
                if count > 0 or size_b > 0:
                    results.append(
                        DiskCleanupItem(
                            item_id=cid,
                            category=cat,
                            name=name,
                            description=desc,
                            path=p_str,
                            total_bytes=size_b,
                            file_count=count,
                            is_file_target=False,
                            is_cookie=is_cookie,
                            default_selected=True,
                            glob_pattern=glob_pat,
                        )
                    )

    results.sort(key=lambda item: (0 if item.is_cookie else 1, -item.total_bytes))
    return results


def _scan_junk_categories(
    on_path: Optional[Callable[[str, str, int, int], None]] = None,
) -> List[JunkCategory]:
    cleanup_items = scan_c_drive_cleanup_items(on_path=on_path)
    # Önbellek / geçici dosyaları JunkCategory formatında (çerezler hariç otomatik temizlik uyumluluğu) döndür
    results = [
        JunkCategory(
            name=it.name,
            path=it.path,
            total_bytes=it.total_bytes,
            file_count=it.file_count,
        )
        for it in cleanup_items
        if not it.is_cookie and not it.is_file_target and not it.glob_pattern
    ]
    results.sort(key=lambda c: c.total_bytes, reverse=True)
    return results


def _scan_dev_disk_hogs() -> List[DevDiskHog]:
    """Geliştirici araçları, yerel AI modelleri, WSL2 sanal diskleri ve eski node_modules boyutlarını salt-okunur ölçer."""
    home = Path.home()
    local_app = Path(os.environ.get("LOCALAPPDATA", str(home / "AppData" / "Local")))
    hogs: List[DevDiskHog] = []
    min_report = 100 * 1024 * 1024  # 100 MB üzeri anlamlı birikimleri raporla

    dir_targets: List[Tuple[str, Path, str, str]] = [
        (
            "Ollama Yerel AI Modelleri",
            home / ".ollama" / "models",
            "AI Modelleri",
            "Model silmek için: `ollama list` ardından `ollama rm <model>` kullanın.",
        ),
        (
            "Hugging Face Hub Modelleri",
            home / ".cache" / "huggingface" / "hub",
            "AI Modelleri",
            "Model temizliği için: `hf cache ls` ile inceleyip tekil olarak kaldırın.",
        ),
        (
            "LM Studio Yerel Modelleri",
            home / ".lmstudio" / "models",
            "AI Modelleri",
            "LM Studio > My Models sekmesinden kullanılmayan modelleri kaldırabilirsiniz.",
        ),
        (
            "Playwright Tarayıcı Önbelleği",
            local_app / "ms-playwright",
            "Geliştirici Önbelleği",
            "Eski tarayıcı sürümlerini Geri Dönüşüm Kutusuna taşıyarak yer açabilirsiniz.",
        ),
        (
            ".NET NuGet Paket Önbelleği",
            home / ".nuget" / "packages",
            "Geliştirici Önbelleği",
            "Temizlemek için: `dotnet nuget locals all --clear` komutunu kullanabilirsiniz.",
        ),
        (
            "pnpm Paket Deposu (Store)",
            local_app / "pnpm" / "store",
            "Geliştirici Önbelleği",
            "Kullanılmayan paketler için: `pnpm store prune` komutunu çalıştırabilirsiniz.",
        ),
    ]

    for name, path, cat, hint in dir_targets:
        if path.exists() and path.is_dir():
            sz, _ = _scan_dir_size(path, max_files=12000)
            if sz >= min_report:
                hogs.append(DevDiskHog(name=name, path=str(path), total_bytes=sz, category=cat, hint=hint))

    # WSL2 sanal diskleri (ext4.vhdx) — salt-okunur boyut kontrolü
    wsl_packages = local_app / "Packages"
    if wsl_packages.exists() and wsl_packages.is_dir():
        try:
            for pkg in wsl_packages.iterdir():
                if not pkg.is_dir():
                    continue
                vhdx = pkg / "LocalState" / "ext4.vhdx"
                if vhdx.exists() and vhdx.is_file():
                    try:
                        sz = vhdx.stat().st_size
                        if sz >= 500 * 1024 * 1024:
                            hogs.append(
                                DevDiskHog(
                                    name=f"WSL2 Sanal Diski ({pkg.name.split('_')[0]})",
                                    path=str(vhdx),
                                    total_bytes=sz,
                                    category="Sanal Disk",
                                    hint="WSL sanal diskleri otomatik küçülmez; `wsl --shutdown` sonrası diskpart/Optimize-VHD ile küçültülebilir.",
                                )
                            )
                    except OSError:
                        continue
        except OSError:
            pass

    # 90+ gündür dokunulmamış eski node_modules klasörleri (hızlı, zaman sınırlı tarama)
    cutoff_ts = time.time() - (90 * 86400)
    deadline = time.monotonic() + 1.5
    search_roots = [
        home / "Desktop",
        home / "Documents",
        home / "Projects",
        home / "Dev",
        home / "source",
    ]
    old_nm_total = 0
    old_nm_count = 0
    first_nm_path = ""
    for root in search_roots:
        if not root.exists() or not root.is_dir() or time.monotonic() > deadline:
            continue
        stack: List[Tuple[Path, int]] = [(root, 0)]
        while stack and time.monotonic() <= deadline and old_nm_count < 25:
            cur, depth = stack.pop()
            if depth > 4:
                continue
            try:
                with os.scandir(cur) as it:
                    for entry in it:
                        if time.monotonic() > deadline:
                            break
                        if not entry.is_dir(follow_symlinks=False):
                            continue
                        lname = entry.name.lower()
                        if lname == "node_modules":
                            try:
                                mtime = entry.stat(follow_symlinks=False).st_mtime
                                if mtime < cutoff_ts:
                                    sz, _ = _scan_dir_size(Path(entry.path), max_files=3000)
                                    if sz >= 20 * 1024 * 1024:
                                        old_nm_total += sz
                                        old_nm_count += 1
                                        if not first_nm_path:
                                            first_nm_path = entry.path
                            except OSError:
                                pass
                            continue
                        if lname in SKIP_DIR_NAMES or lname.startswith("."):
                            continue
                        stack.append((Path(entry.path), depth + 1))
            except OSError:
                continue

    if old_nm_count > 0 and old_nm_total >= min_report:
        hogs.append(
            DevDiskHog(
                name=f"Eski node_modules Klasörleri ({old_nm_count} Proje, 90+ Gün)",
                path=first_nm_path,
                total_bytes=old_nm_total,
                category="Proje Klasörü",
                hint="90+ gündür kullanılmayan projelerdeki `node_modules` klasörleri proje bazlı incelenip temizlenebilir.",
            )
        )

    hogs.sort(key=lambda h: h.total_bytes, reverse=True)
    return hogs


def _count_running_windows_services() -> int:
    if not sys.platform.startswith("win"):
        return 0
    count = 0
    try:
        for svc in psutil.win_service_iter():
            try:
                if svc.status() == "running":
                    count += 1
            except (psutil.NoSuchProcess, psutil.AccessDenied, OSError):
                continue
    except Exception:
        return 0
    return count


def _scan_windows_villains() -> Tuple[List[DiagnosticFinding], int, int]:
    """Bilinen Windows performans suçlularını (bloatware, deneme AV, Copilot+, WebView2, EOL, servis yoğunluğu) analiz eder."""
    findings: List[DiagnosticFinding] = []
    penalty = 0
    running_services = _count_running_windows_services()

    # Süreçleri isim bazlı RAM (MB) ve adet olarak topla
    proc_mem_mb: Dict[str, float] = defaultdict(float)
    proc_cnt: Dict[str, int] = defaultdict(int)
    for proc in psutil.process_iter(["name", "memory_info"]):
        try:
            name = (proc.info.get("name") or "").lower()
            mem = proc.info.get("memory_info")
            if name and mem is not None:
                proc_mem_mb[name] += mem.rss / (1024.0 * 1024.0)
                proc_cnt[name] += 1
        except (psutil.NoSuchProcess, psutil.AccessDenied, psutil.ZombieProcess):
            continue

    def _sum_cluster(prefixes: Tuple[str, ...], exacts: Tuple[str, ...] = ()) -> Tuple[float, int, List[str]]:
        mb = 0.0
        cnt = 0
        matched: List[str] = []
        for pname, pmb in proc_mem_mb.items():
            if pname in exacts or any(pname.startswith(pf) for pf in prefixes):
                mb += pmb
                cnt += proc_cnt[pname]
                matched.append(pname)
        return mb, cnt, matched

    # 1) Deneme Antivirüs & Sahte PC Optimizer tespiti
    av_mb, av_cnt, av_names = _sum_cluster(
        ("mcafee", "mcapexe", "mccsp", "mcuicnt", "norton", "webadvisor", "ccleaner", "glary", "driverbooster", "ascservice"),
        ("ns.exe", "asctray.exe"),
    )
    if av_cnt > 0:
        penalty += 10
        sample = ", ".join(av_names[:3])
        findings.append(
            DiagnosticFinding(
                rec_id="villain_trial_av",
                category="Fazlalık",
                title=f"Deneme Antivirüs / Ağır Optimizer Tespit Edildi ({av_mb:.0f} MB)",
                impact="Yüksek",
                description=(
                    f"Arka planda {av_cnt} süreç ({sample}) çalışıyor. Windows Defender ücretsiz ve "
                    "yeterlidir; deneme antivirüs veya üçüncü parti optimizer uygulamalarını kaldırmak "
                    "sistem tepkisini belirgin biçimde hızlandırır."
                ),
                action_type="open_apps",
            )
        )

    # 2) OEM Bloatware kümeleri
    oem_mb, oem_cnt, oem_names = _sum_cluster(
        ("hpsupport", "hpjumpstart", "dellsupport", "supportassist", "lenovovantage", "imcontroller", "armourycrate", "acercare"),
    )
    if oem_cnt >= 3 or oem_mb >= 180:
        penalty += 6
        sample = ", ".join(oem_names[:3])
        findings.append(
            DiagnosticFinding(
                rec_id="villain_oem_bloat",
                category="Fazlalık",
                title=f"OEM Yardımcı Yazılım Kümesi ({oem_cnt} Süreç • {oem_mb:.0f} MB)",
                impact="Orta",
                description=(
                    f"Üretici yardımcı yazılımları ({sample}) arka planda kaynak tüketiyor. "
                    "'Uygula' ile Yüklü Uygulamalar ekranını açıp kullanmadıklarınızı devre dışı bırakabilirsiniz."
                ),
                action_type="open_apps",
            )
        )

    # 3) Copilot+ PC AI Yığını (WorkloadsSessionHost)
    ai_mb, ai_cnt, _ = _sum_cluster(("workloadssessionhost",))
    if ai_mb >= 500:
        penalty += 6
        findings.append(
            DiagnosticFinding(
                rec_id="villain_copilot_host",
                category="Fazlalık",
                title=f"Windows AI Yığını (WorkloadsSessionHost • {ai_mb:.0f} MB)",
                impact="Orta",
                description=(
                    f"{ai_cnt} adet WorkloadsSessionHost süreci toplam {ai_mb:.0f} MB RAM kullanıyor. "
                    "Recall / Click to Do kullanmıyorsanız Windows Gizlilik ayarlarından kapatabilirsiniz."
                ),
                action_type="open_taskmgr",
            )
        )

    # 4) WebView2 / Teams / Phone Link / Widgets arka plan kümesi
    wv_mb, wv_cnt, wv_names = _sum_cluster(
        ("msedgewebview2", "ms-teams", "crossdeviceservice", "widgetservice", "widgets"),
    )
    if wv_mb >= 450:
        penalty += 5
        sample = ", ".join(wv_names[:3])
        findings.append(
            DiagnosticFinding(
                rec_id="villain_webview_cluster",
                category="Fazlalık",
                title=f"Arka Plan WebView / Uygulama Kümesi ({wv_mb:.0f} MB)",
                impact="Orta",
                description=(
                    f"Teams, Widgets, Phone Link ve WebView2 süreçleri ({sample}) toplam {wv_mb:.0f} MB "
                    "RAM tutuyor. Kullanmadıklarınızın otomatik başlangıcını kapatabilirsiniz."
                ),
                action_type="open_startup",
            )
        )

    # 5) Windows Search aşırı indeksleme
    srch_mb, srch_cnt, _ = _sum_cluster(("searchindexer", "searchprotocolhost"))
    if srch_mb >= 300:
        penalty += 4
        findings.append(
            DiagnosticFinding(
                rec_id="villain_wsearch",
                category="Fazlalık",
                title=f"Windows Search Yüksek Bellek Kullanımı ({srch_mb:.0f} MB)",
                impact="Düşük",
                description=(
                    "Windows Arama indeksleyicisi yüksek kaynak tüketiyor. İndeks kapsamından "
                    "İndirilenler veya büyük proje klasörlerini hariç tutmanız önerilir."
                ),
                action_type="open_search_settings",
            )
        )

    # 6) OneDrive senkronizasyon yükü (unlink etme uyarısı ile)
    od_mb, od_cnt, _ = _sum_cluster(("onedrive",))
    if od_mb >= 350:
        penalty += 4
        findings.append(
            DiagnosticFinding(
                rec_id="villain_onedrive",
                category="Fazlalık",
                title=f"OneDrive Yüksek Arka Plan Yükü ({od_mb:.0f} MB)",
                impact="Düşük",
                description=(
                    "OneDrive yoğun senkronizasyon yapıyor. Bekleyen dosyaları kaybetmemek için "
                    "hesabı kaldırmayın; sistem tepsisindeki OneDrive simgesinden senkronizasyonu geçici duraklatabilirsiniz."
                ),
                action_type="open_taskmgr",
            )
        )

    # 7) Çalışan Windows servis sayısı yoğunluğu
    if running_services > 150:
        penalty += 4
        findings.append(
            DiagnosticFinding(
                rec_id="villain_services_high",
                category="Fazlalık",
                title=f"Yüksek Çalışan Arka Plan Servisi ({running_services} Servis)",
                impact="Düşük",
                description=(
                    f"Sistemde şu an {running_services} adet Windows servisi aktif (temiz kurulumda genelde <130). "
                    "Kullanmadığınız başlangıç ve yardımcı yazılımları azaltmanız önerilir."
                ),
                action_type="open_startup",
            )
        )

    # 8) Windows Sürüm Güncelliği (EOL) & Defender Gerçek Zamanlı Koruma
    if winreg is not None:
        disp_ver = _read_reg_str(
            winreg.HKEY_LOCAL_MACHINE,
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "DisplayVersion",
        )
        build_str = _read_reg_str(
            winreg.HKEY_LOCAL_MACHINE,
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "CurrentBuildNumber",
        )
        try:
            build_num = int(build_str) if build_str.isdigit() else 0
        except ValueError:
            build_num = 0
        if (0 < build_num < 22000) or disp_ver in {"21H2", "22H2", "23H2"}:
            findings.append(
                DiagnosticFinding(
                    rec_id="villain_os_eol",
                    category="Eksik",
                    title=f"Eski Windows Sürümü Tespit Edildi ({disp_ver or build_str})",
                    impact="Orta",
                    description=(
                        "Kullandığınız Windows sürümü güvenlik güncellemelerinin sonuna gelmiş olabilir. "
                        "'Uygula' ile Windows Update ekranını açarak güncellemeleri kontrol edebilirsiniz."
                    ),
                    action_type="open_updates",
                )
            )

        try:
            with winreg.OpenKey(
                winreg.HKEY_LOCAL_MACHINE,
                r"SOFTWARE\Microsoft\Windows Defender\Real-Time Protection",
            ) as dk:
                disabled_rt, _ = winreg.QueryValueEx(dk, "DisableRealtimeMonitoring")
                if int(disabled_rt) == 1:
                    penalty += 8
                    findings.append(
                        DiagnosticFinding(
                            rec_id="villain_defender_off",
                            category="Eksik",
                            title="Windows Defender Gerçek Zamanlı Koruma Kapalı",
                            impact="Yüksek",
                            description=(
                                "Windows Defender gerçek zamanlı koruma devre dışı görünüyor. "
                                "Güvenliğiniz için Windows Güvenliği üzerinden etkinleştirmeniz önerilir."
                            ),
                            action_type="open_security",
                        )
                    )
        except OSError:
            pass

    return findings, penalty, running_services


def capture_system_snapshot() -> Dict[str, float]:
    """Öncesi / Sonrası karşılaştırması için hızlı canlı sistem anlık görüntüsü alır."""
    vm = psutil.virtual_memory()
    sys_drive = os.environ.get("SystemDrive", "C:") + "\\"
    try:
        disk = psutil.disk_usage(sys_drive)
        disk_free_gb = disk.free / (1024.0**3)
    except OSError:
        disk_free_gb = 0.0
    try:
        proc_count = len(psutil.pids())
    except Exception:
        proc_count = 0
    return {
        "free_ram_mb": vm.available / (1024.0 * 1024.0),
        "ram_percent": float(vm.percent),
        "disk_free_gb": disk_free_gb,
        "process_count": float(proc_count),
        "running_services": float(_count_running_windows_services()),
    }


def is_defender_realtime_enabled() -> bool:
    """Windows Defender gerçek zamanlı korumanın açık olup olmadığını kontrol eder."""
    if winreg is None:
        return True
    try:
        with winreg.OpenKey(
            winreg.HKEY_LOCAL_MACHINE,
            r"SOFTWARE\Microsoft\Windows Defender\Real-Time Protection",
        ) as dk:
            disabled_rt, _ = winreg.QueryValueEx(dk, "DisableRealtimeMonitoring")
            return int(disabled_rt) != 1
    except OSError:
        return True


def get_villain_radar() -> Tuple[Tuple[VillainClusterStatus, ...], int, bool]:
    """Geliştirici & Bloatware sekmesi için tüm Windows performans suçlusu kümelerini anlık raporlar."""
    proc_mem_mb: Dict[str, float] = defaultdict(float)
    proc_cnt: Dict[str, int] = defaultdict(int)
    for proc in psutil.process_iter(["name", "memory_info"]):
        try:
            name = (proc.info.get("name") or "").lower()
            mem = proc.info.get("memory_info")
            if name and mem is not None:
                proc_mem_mb[name] += mem.rss / (1024.0 * 1024.0)
                proc_cnt[name] += 1
        except (psutil.NoSuchProcess, psutil.AccessDenied, psutil.ZombieProcess):
            continue

    def _sum_cluster(prefixes: Tuple[str, ...], exacts: Tuple[str, ...] = ()) -> Tuple[float, int]:
        mb = 0.0
        cnt = 0
        for pname, pmb in proc_mem_mb.items():
            if pname in exacts or any(pname.startswith(pf) for pf in prefixes):
                mb += pmb
                cnt += proc_cnt[pname]
        return mb, cnt

    clusters: List[VillainClusterStatus] = []

    av_mb, av_cnt = _sum_cluster(
        ("mcafee", "mcapexe", "mccsp", "mcuicnt", "norton", "webadvisor", "ccleaner", "glary", "driverbooster", "ascservice"),
        ("ns.exe", "asctray.exe"),
    )
    clusters.append(
        VillainClusterStatus(
            name=L("Deneme Antivirüs & Sahte Optimizer", "Trial Antivirus & Fake Optimizers"),
            category=L("Güvenlik / Bloat", "Security / Bloat"),
            process_count=av_cnt,
            ram_mb=av_mb,
            status="Kritik" if av_cnt > 0 else "Temiz",
            detail=L("McAfee/Norton deneme veya sahte hızlandırıcı tespit edildi.", "Trial McAfee/Norton or fake PC optimizer detected.") if av_cnt > 0 else L("Ağır deneme AV veya sahte optimizer çalışmıyor.", "No heavy trial antivirus or fake optimizer running."),
            action_type="open_apps" if av_cnt > 0 else "none",
        )
    )

    oem_mb, oem_cnt = _sum_cluster(
        ("hpsupport", "hpjumpstart", "dellsupport", "supportassist", "lenovovantage", "imcontroller", "armourycrate", "acercare"),
    )
    clusters.append(
        VillainClusterStatus(
            name=L("OEM Üretici Yardımcı Yazılımları", "OEM Preinstalled Helper Suites"),
            category="OEM Bloatware",
            process_count=oem_cnt,
            ram_mb=oem_mb,
            status="Uyarı" if (oem_cnt >= 3 or oem_mb >= 180) else "Temiz",
            detail=L(f"HP/Dell/Lenovo/ASUS/Acer arka plan servisleri ({oem_mb:.0f} MB).", f"HP/Dell/Lenovo/ASUS/Acer background helpers ({oem_mb:.0f} MB).") if oem_cnt > 0 else L("Arka planda OEM bloatware kümesi yok.", "No OEM bloatware cluster active."),
            action_type="open_apps" if (oem_cnt >= 3 or oem_mb >= 180) else "none",
        )
    )

    ai_mb, ai_cnt = _sum_cluster(("workloadssessionhost",))
    clusters.append(
        VillainClusterStatus(
            name=L("Copilot+ AI Yığını (WorkloadsSessionHost)", "Copilot+ AI Stack (WorkloadsSessionHost)"),
            category="Windows AI",
            process_count=ai_cnt,
            ram_mb=ai_mb,
            status="Uyarı" if ai_mb >= 500 else "Temiz",
            detail=L(f"Recall/AI ön yükleme hostu {ai_mb:.0f} MB RAM tutuyor.", f"On-device Recall/AI host holding {ai_mb:.0f} MB RAM.") if ai_cnt > 0 else L("Copilot+ AI host yükü tespit edilmedi.", "No Copilot+ AI host memory load detected."),
            action_type="open_taskmgr" if ai_mb >= 500 else "none",
        )
    )

    wv_mb, wv_cnt = _sum_cluster(("msedgewebview2", "ms-teams", "crossdeviceservice", "widgetservice", "widgets"))
    clusters.append(
        VillainClusterStatus(
            name="WebView2 / Teams / Widgets / Phone Link",
            category=L("Arka Plan Uygulamaları", "Background Apps"),
            process_count=wv_cnt,
            ram_mb=wv_mb,
            status="Uyarı" if wv_mb >= 450 else "Temiz",
            detail=L(f"{wv_cnt} WebView/arka plan süreci toplam {wv_mb:.0f} MB RAM kullanıyor.", f"{wv_cnt} WebView/background processes using {wv_mb:.0f} MB RAM.") if wv_cnt > 0 else L("WebView/Widgets arka plan yükü yok.", "No heavy WebView/Widgets background load."),
            action_type="open_startup" if wv_mb >= 450 else "none",
        )
    )

    srch_mb, srch_cnt = _sum_cluster(("searchindexer", "searchprotocolhost"))
    clusters.append(
        VillainClusterStatus(
            name=L("Windows Search İndeksleyici", "Windows Search Indexer"),
            category=L("Sistem İndeksleme", "System Indexing"),
            process_count=srch_cnt,
            ram_mb=srch_mb,
            status="Uyarı" if srch_mb >= 300 else "Temiz",
            detail=L(f"Arama indeksleyicisi {srch_mb:.0f} MB RAM kullanıyor.", f"Search indexer currently using {srch_mb:.0f} MB RAM.") if srch_cnt > 0 else L("Windows Search normal düzeyde.", "Windows Search is running normally."),
            action_type="open_search_settings" if srch_mb >= 300 else "none",
        )
    )

    od_mb, od_cnt = _sum_cluster(("onedrive",))
    clusters.append(
        VillainClusterStatus(
            name=L("OneDrive Senkronizasyon", "OneDrive Sync Engine"),
            category=L("Bulut Senkronizasyon", "Cloud Sync"),
            process_count=od_cnt,
            ram_mb=od_mb,
            status="Uyarı" if od_mb >= 350 else "Temiz",
            detail=L(f"OneDrive arka planda {od_mb:.0f} MB kullanıyor (hesabı kaldırmayın, geçici duraklatın).", f"OneDrive using {od_mb:.0f} MB in background (pause sync; never auto-unlink).") if od_cnt > 0 else L("OneDrive yüksek yük oluşturmuyor.", "OneDrive is not causing heavy load."),
            action_type="open_taskmgr" if od_mb >= 350 else "none",
        )
    )

    running_services = _count_running_windows_services()
    defender_ok = is_defender_realtime_enabled()
    return tuple(clusters), running_services, defender_ok


def scan_dev_disk_inventory(
    on_step: Optional[Callable[[int, str, str], None]] = None,
) -> Tuple[DevDiskItemStatus, ...]:
    """Geliştirici ve Yerel AI depolama alanlarının tam envanterini (0 MB olsa dahi) salt-okunur çıkarır."""
    home = Path.home()
    local_app = Path(os.environ.get("LOCALAPPDATA", str(home / "AppData" / "Local")))
    roaming_app = Path(os.environ.get("APPDATA", str(home / "AppData" / "Roaming")))

    targets: List[Tuple[str, str, Path, str]] = [
        (L("Ollama Yerel AI Modelleri", "Ollama Local AI Models"), L("AI Modelleri", "AI Models"), home / ".ollama" / "models", L("Komut: `ollama list` / `ollama rm <model>`", "Run `ollama list` / `ollama rm <model>`")),
        (L("Hugging Face Hub Modelleri", "Hugging Face Hub Cache"), L("AI Modelleri", "AI Models"), home / ".cache" / "huggingface" / "hub", L("Komut: `hf cache ls` ile tekil kontrol", "Inspect per model via `hf cache ls`")),
        (L("LM Studio Yerel Modelleri", "LM Studio Local Models"), L("AI Modelleri", "AI Models"), home / ".lmstudio" / "models", L("LM Studio > My Models üzerinden yönetin", "Manage via LM Studio > My Models")),
        (L("Playwright Tarayıcı Önbelleği", "Playwright Browser Cache"), L("Geliştirici", "Developer"), local_app / "ms-playwright", L("Eski tarayıcı sürümleri Geri Dönüşüm Kutusuna taşınabilir", "Stale browser binaries can be moved to Recycle Bin")),
        (L(".NET NuGet Paket Önbelleği", ".NET NuGet Package Cache"), L("Geliştirici", "Developer"), home / ".nuget" / "packages", L("Komut: `dotnet nuget locals all --clear`", "Clean via `dotnet nuget locals all --clear`")),
        (L("Python uv Önbelleği", "Python uv Cache"), L("Geliştirici", "Developer"), local_app / "uv" / "cache", L("Komut: `uv cache prune`", "Prune safely via `uv cache prune`")),
        (L("Python pip Önbelleği", "Python pip Cache"), L("Geliştirici", "Developer"), local_app / "pip" / "cache", L("Komut: `pip cache purge`", "Clean via `pip cache purge`")),
        (L("npm Önbelleği", "npm Package Cache"), L("Geliştirici", "Developer"), roaming_app / "npm-cache", L("Komut: `npm cache clean --force`", "Clean via `npm cache clean --force`")),
        (L("pnpm Paket Deposu", "pnpm Content Store"), L("Geliştirici", "Developer"), local_app / "pnpm" / "store", L("Komut: `pnpm store prune`", "Prune unused packages via `pnpm store prune`")),
        (L("Yarn Önbelleği", "Yarn Cache"), L("Geliştirici", "Developer"), local_app / "Yarn" / "Cache", L("Komut: `yarn cache clean`", "Clean via `yarn cache clean`")),
    ]

    items: List[DevDiskItemStatus] = []
    total_steps = len(targets) + 1
    for idx, (name, cat, path, hint) in enumerate(targets, start=1):
        if on_step is not None:
            pct = 35 + int((idx / total_steps) * 60)
            on_step(pct, L(f"{name} taranıyor...", f"Scanning {name}..."), str(path))
            time.sleep(0.11)
        exists = path.exists() and path.is_dir()
        sz = _scan_dir_size(path, max_files=10000)[0] if exists else 0
        items.append(DevDiskItemStatus(name=name, category=cat, path=str(path), exists=exists, total_bytes=sz, hint=hint))

    # WSL2 sanal diskleri
    wsl_total = 0
    wsl_path = str(local_app / "Packages")
    if on_step is not None:
        on_step(96, L("WSL2 sanal diskleri (ext4.vhdx) kontrol ediliyor...", "Checking WSL2 virtual disks (ext4.vhdx)..."), wsl_path)
        time.sleep(0.14)
    wsl_found = False
    wsl_packages = local_app / "Packages"
    if wsl_packages.exists() and wsl_packages.is_dir():
        try:
            for pkg in wsl_packages.iterdir():
                vhdx = pkg / "LocalState" / "ext4.vhdx"
                if vhdx.exists() and vhdx.is_file():
                    wsl_found = True
                    wsl_path = str(vhdx)
                    wsl_total += vhdx.stat().st_size
        except OSError:
            pass
    items.append(
        DevDiskItemStatus(
            name=L("WSL2 Sanal Diskleri (ext4.vhdx)", "WSL2 Virtual Disks (ext4.vhdx)"),
            category=L("Sanal Disk", "Virtual Disk"),
            path=wsl_path,
            exists=wsl_found,
            total_bytes=wsl_total,
            hint=L("Sadece rapor — WSL sanal diskleri `wsl --shutdown` sonrası küçültülebilir.", "Report-only — compact WSL disks after `wsl --shutdown`."),
        )
    )

    items.sort(key=lambda x: (x.total_bytes, x.exists), reverse=True)
    return tuple(items)


_DOWNLOAD_INSTALLER_EXTS = {".exe", ".msi", ".msix", ".appx", ".iso"}
_DOWNLOAD_ARCHIVE_EXTS = {".zip", ".rar", ".7z", ".tar", ".gz", ".bz2", ".xz"}
_DOWNLOAD_TARGET_EXTS = _DOWNLOAD_INSTALLER_EXTS | _DOWNLOAD_ARCHIVE_EXTS

_DL_NOISE_TOKENS = {
    "setup", "installer", "install", "win", "win32", "win64", "x64", "x86", "amd64", "arm64",
    "windows", "microsoft", "update", "updater", "upgrade", "full", "release", "official",
    "portable", "standalone", "offline", "online", "web", "client", "launcher", "manager",
    "build", "beta", "alpha", "final", "latest", "free", "pro", "plus", "lite", "edition",
    "desktop", "app", "application", "program", "software", "package", "pack", "driver",
    "drivers", "files", "file", "download", "downloads", "archive", "compressed", "version",
    "ver", "rev", "rc", "en", "us", "tr", "global", "multi", "universal", "bundle", "redist",
    "studio", "tools", "tool", "helper", "service", "runtime", "sdk", "bin", "dist", "user",
}

_PROJECT_ARCHIVE_SIGNALS = {
    "src", "source", "project", "proje", "repo", "github", "gitlab", "bitbucket", "backup",
    "yedek", "odev", "homework", "tez", "thesis", "rapor", "report", "sunum", "presentation",
    "workspace", "code", "kod", "photos", "fotograf", "belge", "docs", "document", "master",
    "main", "branch", "export", "dataset", "model", "weights", "checkpoint", "portfolio",
    "design", "figma", "psd", "blender", "render", "footage", "raw", "notes", "notlar",
}


def _tokenize_app_name(raw: str) -> List[str]:
    """Dosya veya program adını sürüm numaraları ve genel gürültü kelimelerinden arındırarak anlamlı tokenlara böler."""
    text = str(raw or "").strip()
    if not text:
        return []
    # CamelCase bölme (örn. VisualStudioCode -> Visual Studio Code, DiscordSetup -> Discord Setup)
    text = re.sub(r"([a-z])([A-Z])", r"\1 \2", text)
    # Sürüm numaralarını temizle (v1.2.3, 2024.1, 64bit vb.)
    text = re.sub(r"\bv?\d+(?:\.\d+)+[a-z0-9-]*\b", " ", text, flags=re.IGNORECASE)
    text = re.sub(r"\b(?:32|64)\s*bit\b", " ", text, flags=re.IGNORECASE)
    raw_tokens = re.findall(r"[a-zA-Z0-9]+", text.lower())
    out: List[str] = []
    seen: set[str] = set()
    for tok in raw_tokens:
        if len(tok) < 2 or tok.isdigit():
            continue
        if tok in _DL_NOISE_TOKENS:
            continue
        if tok not in seen:
            seen.add(tok)
            out.append(tok)
    return out


def _collect_installed_app_signatures() -> List[Tuple[str, Tuple[str, ...]]]:
    """Windows Uninstall kayıt defteri anahtarları ve standart kurulum klasörlerinden kurulu uygulamaları toplar."""
    names_by_norm: Dict[str, str] = {}

    def _add(name: str) -> None:
        clean = str(name or "").strip()
        if not clean or len(clean) < 2:
            return
        key = clean.lower()
        if key not in names_by_norm:
            names_by_norm[key] = clean

    if winreg is not None:
        uninstall_paths = (
            (winreg.HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
            (winreg.HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall"),
            (winreg.HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Uninstall"),
        )
        for hive, subkey in uninstall_paths:
            try:
                with winreg.OpenKey(hive, subkey) as root_key:
                    sub_count = winreg.QueryInfoKey(root_key)[0]
                    for idx in range(sub_count):
                        try:
                            sk_name = winreg.EnumKey(root_key, idx)
                            with winreg.OpenKey(root_key, sk_name) as app_key:
                                disp = ""
                                try:
                                    val, _ = winreg.QueryValueEx(app_key, "DisplayName")
                                    disp = str(val or "").strip()
                                except OSError:
                                    pass
                                if disp:
                                    _add(disp)
                                try:
                                    icon_val, _ = winreg.QueryValueEx(app_key, "DisplayIcon")
                                    icon_str = str(icon_val or "").split(",")[0].strip().strip('"')
                                    if icon_str and icon_str.lower().endswith(".exe"):
                                        stem = Path(icon_str).stem
                                        if len(stem) >= 4 and stem.lower() not in _DL_NOISE_TOKENS:
                                            _add(f"{disp} {stem}" if disp else stem)
                                except OSError:
                                    pass
                        except OSError:
                            continue
            except OSError:
                continue

    # Standart kurulum dizinleri (1 seviye hızlı tarama)
    prog_dirs = [
        Path(os.environ.get("ProgramFiles", r"C:\Program Files")),
        Path(os.environ.get("ProgramFiles(x86)", r"C:\Program Files (x86)")),
        Path(os.environ.get("LOCALAPPDATA", "")) / "Programs",
    ]
    for pdir in prog_dirs:
        if not str(pdir) or not pdir.is_dir():
            continue
        try:
            with os.scandir(pdir) as it:
                for entry in it:
                    try:
                        if entry.is_dir(follow_symlinks=False):
                            _add(entry.name)
                    except OSError:
                        continue
        except OSError:
            continue

    sigs: List[Tuple[str, Tuple[str, ...]]] = []
    for display_name in names_by_norm.values():
        toks = tuple(_tokenize_app_name(display_name))
        if toks:
            sigs.append((display_name, toks))
    return sigs


def _match_download_to_installed(
    file_stem: str,
    installed_sigs: Sequence[Tuple[str, Tuple[str, ...]]],
) -> str:
    """Dosya adını kurulu uygulama imzalarıyla yüksek hassasiyetle eşleştirir."""
    f_tokens = _tokenize_app_name(file_stem)
    if not f_tokens:
        return ""
    f_set = set(f_tokens)
    f_joined = "".join(f_tokens)

    best_name = ""
    best_score = 0
    for disp_name, app_toks in installed_sigs:
        app_set = set(app_toks)
        overlap = f_set & app_set
        if not overlap:
            # Bitişik yazılmış eşleşme (örn. vscode <-> visual studio code yerine vs code, winrar <-> win rar)
            app_joined = "".join(app_toks)
            if len(f_joined) >= 5 and len(app_joined) >= 5 and (f_joined == app_joined or (len(app_joined) >= 6 and app_joined in f_joined)):
                score = 80
            else:
                continue
        else:
            # Tek token eşleşmesinde en az 4+ karakterli özgün bir marka/uygulama adı olmalı
            if len(overlap) == 1:
                only = next(iter(overlap))
                if len(only) < 4:
                    continue
                # Uygulamanın ilk ana tokenı eşleşiyorsa güçlü kabul et
                if only != app_toks[0] and only != f_tokens[0]:
                    continue
                score = 60 + min(25, len(only) * 2)
            else:
                score = 90 + len(overlap) * 15

        if score > best_score:
            best_score = score
            best_name = disp_name
    return best_name


def _looks_like_project_archive(file_stem: str, ext: str) -> bool:
    """Arşiv dosyasının kullanıcının kendi proje, kaynak kod, ödev veya kişisel yedeği olup olmadığını kontrol eder."""
    if ext not in _DOWNLOAD_ARCHIVE_EXTS:
        return False
    low = file_stem.lower()
    parts = set(re.findall(r"[a-zA-Z0-9]+", low))
    if parts & _PROJECT_ARCHIVE_SIGNALS:
        return True
    # Tarih/sürüm etiketli kişisel çalışma arşivi örüntüleri (örn. sunum_2026, proje-final)
    if any(sig in low for sig in ("proje", "project", "yedek", "backup", "odev", "thesis", "source", "workspace")):
        return True
    return False


def analyze_downloads_lifecycle(
    downloads_dir: Optional[Path] = None,
    min_size_mb: float = 15.0,
    installed_apps: Optional[Sequence[str]] = None,
    now_ts: Optional[float] = None,
) -> List[DownloadLifecycleItem]:
    """Downloads klasöründeki büyük kurulum ve arşiv dosyalarını yaş, kurulu uygulama eşleşmesi
    ve güvenlik kurallarına göre analiz eder (100% salt okunur)."""
    target_dir = Path(downloads_dir) if downloads_dir is not None else (Path.home() / "Downloads")
    if not target_dir.exists() or not target_dir.is_dir():
        return []

    min_bytes = max(0, int(min_size_mb * 1024 * 1024))
    ref_ts = time.time() if now_ts is None else float(now_ts)

    if installed_apps is not None:
        installed_sigs = [
            (str(nm).strip(), tuple(_tokenize_app_name(str(nm))))
            for nm in installed_apps
            if str(nm).strip() and _tokenize_app_name(str(nm))
        ]
    else:
        installed_sigs = _collect_installed_app_signatures()

    results: List[DownloadLifecycleItem] = []
    try:
        with os.scandir(target_dir) as it:
            for entry in it:
                try:
                    if not entry.is_file(follow_symlinks=False):
                        continue
                    ext = Path(entry.name).suffix.lower()
                    if ext not in _DOWNLOAD_TARGET_EXTS:
                        continue
                    st = entry.stat(follow_symlinks=False)
                    sz = int(st.st_size)
                    if sz < min_bytes:
                        continue

                    ctime = float(st.st_ctime)
                    mtime = float(st.st_mtime)
                    latest_ts = max(ctime, mtime)
                    age_days = max(0, int((ref_ts - latest_ts) // 86400))

                    stem = Path(entry.name).stem
                    matched_app = _match_download_to_installed(stem, installed_sigs)
                    is_project = (not matched_app) and _looks_like_project_archive(stem, ext)

                    # Yaşam döngüsü sınıflandırması & güvenli koruma kuralları
                    if age_days < 14:
                        status_key = "recent_active"
                        status_label = L("Yeni / Aktif", "New / Active")
                        priority_score = 5
                        protected = True
                        default_selected = False
                        recommendation = (
                            L(
                                f"Son 14 gün içinde indirildi ({age_days} gün önce) — varsayılan olarak korunur"
                                + (f" (kurulu eşleşme: {matched_app})." if matched_app else "."),
                                f"Downloaded within the last 14 days ({age_days}d ago) — protected by default"
                                + (f" (matches installed: {matched_app})." if matched_app else "."),
                            )
                        )
                    elif is_project:
                        status_key = "protected_project"
                        status_label = L("Proje / Kaynak Arşivi • Korunur", "Project / Source Archive • Protected")
                        priority_score = 10
                        protected = True
                        default_selected = False
                        recommendation = L(
                            f"Olası proje/kaynak veya kişisel arşiv ({age_days} gün önce) — yanlışlıkla silinmemesi için varsayılan olarak korunur.",
                            f"Possible project/source or personal archive ({age_days}d old) — protected by default.",
                        )
                    elif matched_app and age_days >= 30:
                        status_key = "installed_old"
                        status_label = L("Kurulu Görünüyor • Eski", "Appears Installed • Old")
                        priority_score = 100
                        protected = False
                        default_selected = True
                        recommendation = L(
                            f"'{matched_app}' sistemde kurulu görünüyor ve bu kurulum dosyası {age_days} gündür bekliyor — Geri Dönüşüm Kutusuna güvenle taşınabilir.",
                            f"'{matched_app}' appears installed and this file is {age_days}d old — safe to move to Recycle Bin.",
                        )
                    elif age_days >= 60:
                        status_key = "stale_archive"
                        status_label = L("Eski Arşiv/Kurulum", "Old Archive/Installer")
                        priority_score = 75
                        protected = False
                        default_selected = True
                        recommendation = L(
                            f"{age_days} gündür dokunulmamış büyük kurulum/arşiv — Geri Dönüşüm Kutusuna taşınarak {format_bytes(sz)} yer açılabilir.",
                            f"Untouched for {age_days} days — moving to Recycle Bin reclaims {format_bytes(sz)}.",
                        )
                    elif matched_app:
                        status_key = "installed_recent"
                        status_label = L("Kurulu Görünüyor", "Appears Installed")
                        priority_score = 65
                        protected = False
                        default_selected = False
                        recommendation = L(
                            f"'{matched_app}' sistemde kurulu görünüyor ({age_days} gün önce indi) — ihtiyacınız yoksa güvenle Geri Dönüşüm Kutusuna taşıyabilirsiniz.",
                            f"'{matched_app}' appears installed ({age_days}d old) — safe to recycle if no longer needed.",
                        )
                    else:
                        status_key = "aging_file"
                        status_label = L("Bekleyen Kurulum/Arşiv", "Aging Installer/Archive")
                        priority_score = 35
                        protected = False
                        default_selected = False
                        recommendation = L(
                            f"{age_days} gün önce indirildi — 60 günden yeni olduğu için otomatik seçilmedi; isterseniz inceleyip taşıyabilirsiniz.",
                            f"Downloaded {age_days}d ago — under 60 days old so not pre-selected; review before recycling.",
                        )

                    norm_p = os.path.normcase(os.path.abspath(entry.path))
                    iid = "dl_" + hashlib.md5(norm_p.encode("utf-8", errors="ignore")).hexdigest()[:10]
                    results.append(
                        DownloadLifecycleItem(
                            item_id=iid,
                            name=entry.name,
                            path=entry.path,
                            extension=ext,
                            size_bytes=sz,
                            size_human=format_bytes(sz),
                            created_at=datetime.fromtimestamp(ctime).strftime("%Y-%m-%d %H:%M"),
                            modified_at=datetime.fromtimestamp(mtime).strftime("%Y-%m-%d %H:%M"),
                            age_days=age_days,
                            installed_match=matched_app,
                            status_key=status_key,
                            status_label=status_label,
                            priority_score=priority_score,
                            protected=protected,
                            default_selected=default_selected,
                            recommendation=recommendation,
                        )
                    )
                except OSError:
                    continue
    except OSError as exc:
        _log.debug("Downloads yaşam döngüsü taranamadı (%s): %s", target_dir, exc)

    results.sort(key=lambda x: (-x.priority_score, -x.size_bytes, -x.age_days, x.name.lower()))
    return results


def _scan_large_downloads() -> Tuple[int, int, Path]:
    downloads = Path.home() / "Downloads"
    if not downloads.exists():
        return 0, 0, downloads

    installer_exts = {".exe", ".msi", ".iso", ".zip", ".rar", ".7z"}
    min_size = 50 * 1024 * 1024  # 50 MB
    count = 0
    total_bytes = 0

    try:
        with os.scandir(downloads) as it:
            for entry in it:
                try:
                    if not entry.is_file(follow_symlinks=False):
                        continue
                    ext = Path(entry.name).suffix.lower()
                    if ext in installer_exts:
                        sz = entry.stat(follow_symlinks=False).st_size
                        if sz >= min_size:
                            count += 1
                            total_bytes += sz
                except OSError:
                    continue
    except OSError:
        pass

    return count, total_bytes, downloads


def get_available_drives() -> List[DriveInfo]:
    """Sistemde erişilebilir olan yerel/harici diskleri (C:, D:, E: ...) döndürür."""
    sys_letter = os.environ.get("SystemDrive", "C:").upper().rstrip("\\")
    drives: List[DriveInfo] = []
    seen: set[str] = set()

    try:
        parts = psutil.disk_partitions(all=False)
    except Exception:
        parts = []

    for part in parts:
        opts_low = (part.opts or "").lower()
        if "cdrom" in opts_low or not part.fstype:
            continue
        mp = part.mountpoint
        if not mp:
            continue
        letter = mp.rstrip("\\").upper() if sys.platform.startswith("win") else mp
        if not letter or letter in seen:
            continue
        try:
            usage = psutil.disk_usage(mp)
            if usage.total <= 0:
                continue
        except OSError:
            continue
        seen.add(letter)
        drives.append(
            DriveInfo(
                letter=letter,
                mountpoint=mp,
                total_gb=usage.total / (1024**3),
                free_gb=usage.free / (1024**3),
                used_pct=float(usage.percent),
                is_system=(letter == sys_letter),
            )
        )

    if not drives:
        fallback_mp = sys_letter + "\\" if sys.platform.startswith("win") else "/"
        try:
            usage = psutil.disk_usage(fallback_mp)
            drives.append(
                DriveInfo(
                    letter=sys_letter,
                    mountpoint=fallback_mp,
                    total_gb=usage.total / (1024**3),
                    free_gb=usage.free / (1024**3),
                    used_pct=float(usage.percent),
                    is_system=True,
                )
            )
        except OSError:
            pass

    drives.sort(key=lambda d: (0 if d.is_system else 1, d.letter))
    return drives


PROTECTED_DUP_DIR_TOKENS = (
    "documents",
    "belgeler",
    "my documents",
    "saved games",
    "my games",
    "savegames",
    "gamesaves",
    "game saves",
    "saves",
    "save",
    "steam",
    "epic games",
    "riot games",
    "ubisoft",
    "rockstar",
    "electronic arts",
    "ea games",
    "paradox",
    "larian",
    "fromsoftware",
    "cd projekt",
    "minecraft",
    "roblox",
    "appdata",
    "programdata",
)

PROTECTED_SAVE_EXTENSIONS = {
    ".sav",
    ".save",
    ".srm",
    ".slot",
    ".ess",
    ".fos",
    ".skse",
    ".sl2",
    ".bak",
    ".cfg",
    ".ini",
    ".dat",
}


def _is_protected_duplicate_path(path: Path) -> bool:
    """Belgelerim (Documents) ve oyun save klasör/dosyalarını kesin olarak korur."""
    low_parts = [p.lower() for p in path.parts]
    for part in low_parts:
        for tok in PROTECTED_DUP_DIR_TOKENS:
            if part == tok or (len(tok) >= 5 and tok in part):
                return True
    if path.suffix.lower() in PROTECTED_SAVE_EXTENSIONS:
        return True
    return False


def _roots_for_drive(drive_letter: str) -> Tuple[List[Path], List[Path]]:
    """Yalnızca C: (sistem diski) üzerindeki güvenli kullanıcı klasörlerini döndürür.
    Belgelerim (Documents) ve oyun save klasörleri kesinlikle hariç tutulur."""
    norm_letter = drive_letter.upper().rstrip("\\")
    sys_letter = os.environ.get("SystemDrive", "C:").upper().rstrip("\\")
    home = Path.home()

    roots: List[Path] = []
    direct_files: List[Path] = []

    if norm_letter != sys_letter:
        return roots, direct_files

    # Yalnızca güvenli medya/indirme klasörleri (Documents / Saved Games KESİNLİKLE HARİÇ!)
    for sub in ("Downloads", "Desktop", "Pictures", "Videos", "Music"):
        cand = home / sub
        if cand.exists() and cand.is_dir() and not _is_protected_duplicate_path(cand):
            roots.append(cand)

    return roots, direct_files


def scan_duplicates_for_drive(
    drive_letter: str,
    min_file_bytes: int = 51_200,
    max_depth: int = 5,
    max_scanned_files: int = 20_000,
    max_groups: int = 80,
    progress_cb: Optional[ProgressCallback] = None,
) -> List[DuplicateGroup]:
    """Belirli bir diskteki (C:, D:, ...) artık/yinelenen dosyaları SHA-256 ile güvenli biçimde tarar."""
    norm_letter = drive_letter.upper().rstrip("\\")
    drive_tag = norm_letter.replace(":", "").replace("\\", "").replace("/", "") or "DRV"
    roots, direct_files = _roots_for_drive(norm_letter)

    size_map: Dict[int, List[Path]] = defaultdict(list)
    seen_paths: set[str] = set()
    scanned = 0

    def _emit(pct: int, msg: str, status: str) -> None:
        if progress_cb is not None:
            progress_cb(pct, msg, status)

    _emit(
        8,
        L(
            f"Disk {norm_letter} taranıyor...||{norm_letter}\\",
            f"Scanning drive {norm_letter}...||{norm_letter}\\",
        ),
        L(f"Durum: {norm_letter} diski taranıyor", f"Status: Scanning drive {norm_letter}"),
    )

    for df in direct_files:
        try:
            norm = os.path.normcase(os.path.abspath(str(df)))
            if norm in seen_paths:
                continue
            seen_paths.add(norm)
            sz = df.stat().st_size
            scanned += 1
            if sz >= min_file_bytes:
                size_map[sz].append(df)
        except OSError:
            continue

    total_roots = max(1, len(roots))
    last_emit_ts = time.monotonic()

    for r_idx, root in enumerate(roots):
        if not root.exists() or not root.is_dir():
            continue
        base_pct = 12 + int((r_idx / total_roots) * 56)
        _emit(
            base_pct,
            L(
                f"Disk {norm_letter} gereksiz dosyalar taranıyor...||{root}",
                f"Scanning residual files on {norm_letter}...||{root}",
            ),
            L(f"Durum: {norm_letter} taranıyor", f"Status: Scanning {norm_letter}"),
        )
        stack: List[Tuple[Path, int]] = [(root, 0)]
        while stack and scanned < max_scanned_files:
            current, depth = stack.pop()
            now_ts = time.monotonic()
            if progress_cb is not None and (now_ts - last_emit_ts) >= 0.14:
                last_emit_ts = now_ts
                _emit(
                    min(70, base_pct + 2),
                    L(
                        f"Disk {norm_letter} taranıyor ({scanned:,} dosya)...||{current}",
                        f"Scanning {norm_letter} ({scanned:,} files)...||{current}",
                    ),
                    L(f"Durum: {norm_letter} taranıyor", f"Status: Scanning {norm_letter}"),
                )
            try:
                with os.scandir(current) as it:
                    for entry in it:
                        if scanned >= max_scanned_files:
                            break
                        try:
                            if entry.is_symlink():
                                continue
                            if entry.is_dir(follow_symlinks=False):
                                dir_low = entry.name.lower()
                                is_skip_dir = (
                                    dir_low in SKIP_DIR_NAMES
                                    or dir_low in DRIVE_SKIP_ROOT_DIRS
                                    or dir_low.startswith((".", "$"))
                                    or "save" in dir_low
                                    or "backup" in dir_low
                                    or "document" in dir_low
                                    or "belgeler" in dir_low
                                    or _is_protected_duplicate_path(Path(entry.path))
                                )
                                if depth < max_depth and not is_skip_dir:
                                    stack.append((Path(entry.path), depth + 1))
                            elif entry.is_file(follow_symlinks=False):
                                f_path = Path(entry.path)
                                if _is_protected_duplicate_path(f_path):
                                    continue
                                ext = f_path.suffix.lower()
                                if ext not in USER_DUPLICATE_EXTENSIONS:
                                    continue
                                norm = os.path.normcase(os.path.abspath(entry.path))
                                if norm in seen_paths:
                                    continue
                                seen_paths.add(norm)
                                sz = entry.stat(follow_symlinks=False).st_size
                                scanned += 1
                                if sz >= min_file_bytes:
                                    size_map[sz].append(Path(entry.path))
                        except OSError:
                            continue
            except OSError:
                continue

    _emit(
        76,
        L(
            f"Disk {norm_letter} için hızlı ön-imza eşleştirmesi yapılıyor...||{norm_letter}\\",
            f"Matching partial signatures on {norm_letter}...||{norm_letter}\\",
        ),
        L(f"Durum: {norm_letter} doğrulanıyor", f"Status: Verifying {norm_letter}"),
    )

    # Aşama 2: Aynı boyuttaki dosyalar için kısmi hash
    partial_map: Dict[Tuple[int, str], List[Path]] = defaultdict(list)
    for sz, paths in size_map.items():
        if len(paths) < 2:
            continue
        for p in paths:
            ph = _partial_hash(p)
            if ph is not None:
                partial_map[(sz, ph)].append(p)

    _emit(
        88,
        L(
            f"Disk {norm_letter} için tam SHA-256 doğrulaması yapılıyor...||{norm_letter}\\",
            f"Running full SHA-256 verification on {norm_letter}...||{norm_letter}\\",
        ),
        L(f"Durum: {norm_letter} SHA-256 doğrulama", f"Status: SHA-256 verifying {norm_letter}"),
    )

    # Aşama 3: Tam SHA-256 doğrulama
    full_map: Dict[Tuple[int, str], List[Path]] = defaultdict(list)
    for (sz, _), paths in partial_map.items():
        if len(paths) < 2:
            continue
        for p in paths:
            fh = _full_hash(p)
            if fh is not None:
                full_map[(sz, fh)].append(p)

    groups: List[DuplicateGroup] = []
    group_counter = 0
    item_counter = 0

    ranked = sorted(
        [
            (sz, paths)
            for (sz, _), paths in full_map.items()
            if len(paths) >= 2
        ],
        key=lambda pair: (pair[0] * (len(pair[1]) - 1), pair[0]),
        reverse=True,
    )

    for sz, paths in ranked[:max_groups]:
        # En kısa yola / en eski zamana sahip olanı orijinal olarak işaretle
        def _sort_key(p: Path) -> Tuple[int, float]:
            try:
                mtime = p.stat().st_mtime
            except OSError:
                mtime = float("inf")
            return (len(str(p)), mtime)

        ordered = sorted(paths, key=_sort_key)
        original = ordered[0]
        copies_list: List[DuplicateItem] = []
        for copy_path in ordered[1:]:
            item_counter += 1
            copies_list.append(
                DuplicateItem(
                    item_id=f"dup_{drive_tag}_{item_counter}",
                    path=str(copy_path),
                    size_bytes=sz,
                )
            )
        group_counter += 1
        groups.append(
            DuplicateGroup(
                group_id=f"grp_{drive_tag}_{group_counter}",
                title=original.name,
                match_percent=100,
                original_path=str(original),
                copies=tuple(copies_list),
                drive=norm_letter,
            )
        )

    _emit(
        100,
        L(
            f"Disk {norm_letter} taraması tamamlandı ({len(groups)} grup)||Disk {norm_letter} • {scanned:,} dosya incelendi",
            f"Drive {norm_letter} scan complete ({len(groups)} groups)||Drive {norm_letter} • {scanned:,} files checked",
        ),
        L(f"Durum: {norm_letter} taraması tamamlandı", f"Status: Drive {norm_letter} scan complete"),
    )

    return groups


def _scan_duplicates(
    min_file_bytes: int = 51_200,
    max_depth: int = 4,
    max_scanned_files: int = 12_000,
    max_groups: int = 60,
    drive_letter: Optional[str] = None,
    progress_cb: Optional[ProgressCallback] = None,
) -> List[DuplicateGroup]:
    """Yalnızca C: (sistem diski) üzerindeki güvenli klasörleri (Belgelerim & oyun save hariç) tarar."""
    sys_letter = os.environ.get("SystemDrive", "C:").upper().rstrip("\\")
    return scan_duplicates_for_drive(
        drive_letter=sys_letter,
        min_file_bytes=min_file_bytes,
        max_depth=max_depth,
        max_scanned_files=max_scanned_files,
        max_groups=max_groups,
        progress_cb=progress_cb,
    )


def _get_startup_items() -> List[str]:
    items: List[str] = []
    if winreg is not None:
        reg_paths = [
            (winreg.HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Run"),
            (winreg.HKEY_LOCAL_MACHINE, r"Software\Microsoft\Windows\CurrentVersion\Run"),
        ]
        for hive, subkey in reg_paths:
            try:
                with winreg.OpenKey(hive, subkey) as key:
                    idx = 0
                    while True:
                        try:
                            name, _, _ = winreg.EnumValue(key, idx)
                            items.append(name)
                            idx += 1
                        except OSError:
                            break
            except OSError:
                continue

    startup_dir = (
        Path(os.environ.get("APPDATA", ""))
        / "Microsoft"
        / "Windows"
        / "Start Menu"
        / "Programs"
        / "Startup"
    )
    if startup_dir.exists() and startup_dir.is_dir():
        try:
            for entry in startup_dir.iterdir():
                if entry.is_file() and entry.name.lower() != "desktop.ini":
                    items.append(entry.stem)
        except OSError:
            pass

    # Tekrarları temizle
    return sorted(set(items))


def get_top_ram_processes(limit: int = 5) -> List[Tuple[str, float]]:
    usage_by_name: Dict[str, float] = defaultdict(float)
    for proc in psutil.process_iter(["name", "memory_info"]):
        try:
            info = proc.info
            name = info.get("name") or "Bilinmeyen"
            mem = info.get("memory_info")
            if mem is not None:
                usage_by_name[name] += mem.rss / (1024.0 * 1024.0)
        except (psutil.NoSuchProcess, psutil.AccessDenied, psutil.ZombieProcess):
            continue

    ranked = sorted(usage_by_name.items(), key=lambda x: x[1], reverse=True)
    return ranked[:limit]


def get_live_system_metrics(non_blocking: bool = False) -> Tuple[SystemMetricData, ...]:
    """Anlık CPU, RAM, Disk metriklerini okur."""
    cpu_pct = psutil.cpu_percent(interval=None if non_blocking else 0.15)
    cores_phys = psutil.cpu_count(logical=False) or 0
    cores_log = psutil.cpu_count(logical=True) or 1
    vm = psutil.virtual_memory()
    sys_drive = os.environ.get("SystemDrive", "C:") + "\\"
    try:
        disk = psutil.disk_usage(sys_drive)
    except OSError:
        disk = psutil.disk_usage(str(Path.home()))

    ram_used_gb = vm.used / (1024**3)
    ram_total_gb = vm.total / (1024**3)
    disk_used_gb = disk.used / (1024**3)
    disk_total_gb = disk.total / (1024**3)
    disk_free_gb = disk.free / (1024**3)

    cpu_state = L("Yüksek yük", "High load") if cpu_pct >= 75 else (L("Orta yük", "Moderate load") if cpu_pct >= 45 else L("Normal yük", "Normal load"))
    ram_state = L("Yüksek", "High") if vm.percent >= 80 else (L("Dengeli", "Balanced") if vm.percent >= 55 else L("Rahat", "Comfortable"))

    return (
        SystemMetricData(
            key="CPU",
            title=L("CPU Kullanımı", "CPU Usage"),
            value=L(f"%{cpu_pct:.0f}", f"{cpu_pct:.0f}%"),
            subtitle=L(f"{cores_phys} Fiziksel / {cores_log} Mantıksal • {cpu_state}", f"{cores_phys} Physical / {cores_log} Logical • {cpu_state}"),
            ratio=min(1.0, max(0.0, cpu_pct / 100.0)),
        ),
        SystemMetricData(
            key="RAM",
            title=L("RAM Belleği", "Memory (RAM)"),
            value=f"{ram_used_gb:.1f} / {ram_total_gb:.1f} GB",
            subtitle=L(f"%{vm.percent:.0f} kullanımda • {ram_state}", f"{vm.percent:.0f}% used • {ram_state}"),
            ratio=min(1.0, max(0.0, vm.percent / 100.0)),
        ),
        SystemMetricData(
            key="Disk",
            title=L(f"Disk Alanı ({sys_drive.rstrip(chr(92))})", f"Disk Space ({sys_drive.rstrip(chr(92))})"),
            value=f"{disk_used_gb:.0f} / {disk_total_gb:.0f} GB",
            subtitle=L(f"%{disk.percent:.0f} dolu • {disk_free_gb:.1f} GB boş", f"{disk.percent:.0f}% used • {disk_free_gb:.1f} GB free"),
            ratio=min(1.0, max(0.0, disk.percent / 100.0)),
        ),
    )


def run_real_system_scan(progress_cb: Optional[ProgressCallback] = None) -> ScanResult:
    """Bilgisayarı salt-okunur olarak tarar; adım adım taranan konumu raporlar."""
    def emit(pct: int, msg: str, status: str, pace: float = 0.0) -> None:
        if progress_cb is not None:
            progress_cb(pct, msg, status)
        if pace > 0.0:
            time.sleep(pace)

    sys_drive = os.environ.get("SystemDrive", "C:") + "\\"
    home = Path.home()

    emit(
        6,
        L(
            f"CPU, RAM ve sistem diski ölçülüyor...||{sys_drive} • Bellek ve İşlemci Sensörleri",
            f"Measuring CPU, RAM, and system drive...||{sys_drive} • Memory & CPU Sensors",
        ),
        L("Durum: Donanım ölçülüyor", "Status: Measuring hardware"),
        pace=0.28,
    )
    metrics = get_live_system_metrics()
    vm = psutil.virtual_memory()
    try:
        disk = psutil.disk_usage(sys_drive)
    except OSError:
        disk = psutil.disk_usage(str(home))
    uptime_hours = max(0.0, (time.time() - psutil.boot_time()) / 3600.0)

    def _on_junk_path(name: str, path_str: str, idx: int, total: int) -> None:
        pct = 12 + int((idx / max(1, total)) * 28)
        emit(
            pct,
            L(
                f"Geçici dosyalar ve önbellekler taranıyor ({name})||{path_str}",
                f"Scanning temporary files and caches ({name})||{path_str}",
            ),
            L("Durum: Önbellek taranıyor", "Status: Scanning caches"),
            pace=0.20,
        )

    junk_categories = _scan_junk_categories(on_path=_on_junk_path)
    total_junk_bytes = sum(c.total_bytes for c in junk_categories)
    total_junk_files = sum(c.file_count for c in junk_categories)

    emit(
        46,
        L(
            f"İndirilenler'deki büyük kurulum ve arşivler taranıyor...||{home / 'Downloads'}",
            f"Scanning large installers & archives in Downloads...||{home / 'Downloads'}",
        ),
        L("Durum: İndirilenler taranıyor", "Status: Scanning Downloads"),
        pace=0.28,
    )
    large_dl_count, large_dl_bytes, dl_path = _scan_large_downloads()
    downloads_lifecycle = tuple(analyze_downloads_lifecycle(downloads_dir=dl_path, min_size_mb=15.0))

    drives_list = get_available_drives()
    drives_str = " • ".join(d.letter for d in drives_list) or sys_drive.rstrip("\\")
    duplicate_groups: List[DuplicateGroup] = []
    for d_idx, drv in enumerate(drives_list):
        d_pct = 54 + int((d_idx / max(1, len(drives_list))) * 14)
        emit(
            d_pct,
            L(
                f"Disk {drv.letter} artık & kopya dosyalar SHA-256 ile taranıyor...||{drv.mountpoint} ({drives_str})",
                f"Verifying residual & duplicate files on {drv.letter} via SHA-256...||{drv.mountpoint} ({drives_str})",
            ),
            L(f"Durum: {drv.letter} gereksiz dosyalar taranıyor", f"Status: Scanning {drv.letter} unnecessary files"),
            pace=0.22,
        )
        duplicate_groups.extend(
            scan_duplicates_for_drive(
                drive_letter=drv.letter,
                max_depth=4,
                max_scanned_files=12_000,
                max_groups=60,
            )
        )
    total_dup_files = sum(len(g.copies) for g in duplicate_groups)
    total_dup_bytes = sum(sum(c.size_bytes for c in g.copies) for g in duplicate_groups)

    emit(
        70,
        L(
            f"Geliştirici ve yerel AI disk alanları analiz ediliyor...||{home / '.ollama'} • .cache\\huggingface • WSL2 • node_modules",
            f"Analyzing developer & local AI storage...||{home / '.ollama'} • .cache\\huggingface • WSL2 • node_modules",
        ),
        L("Durum: Geliştirici diskleri taranıyor", "Status: Scanning dev storage"),
        pace=0.30,
    )
    dev_disk_hogs = _scan_dev_disk_hogs()

    emit(
        82,
        L(
            r"Başlangıç kayıtları ve Windows arka plan suçluları inceleniyor...||HKCU/HKLM\...\Run • Çalışan Süreçler & Servisler",
            r"Inspecting startup items & background villains...||HKCU/HKLM\...\Run • Running Processes & Services",
        ),
        L("Durum: Arka plan radarı", "Status: Background radar"),
        pace=0.30,
    )
    startup_items = _get_startup_items()
    top_ram = get_top_ram_processes(limit=5)
    villain_findings, villain_penalty, running_services_count = _scan_windows_villains()

    emit(
        93,
        L(
            "Windows Defender, sürüm güncelliği ve sağlık skoru hesaplanıyor...||Sistem Sağlık & Aksiyon Raporu",
            "Checking Windows Defender, OS version & health score...||System Health & Action Report",
        ),
        L("Durum: Rapor hazırlanıyor", "Status: Building report"),
        pace=0.28,
    )

    findings: List[DiagnosticFinding] = []
    score = 100 - min(22, villain_penalty)

    # 1. Disk alanı eksikliği kontrolü
    disk_free_gb = disk.free / (1024**3)
    if disk.percent >= 90 or disk_free_gb < 15:
        score -= 22
        findings.append(
            DiagnosticFinding(
                rec_id="find_disk_low",
                category="Eksik",
                title=L("Kritik Düzeyde Düşük Boş Disk Alanı", "Critically Low Free Disk Space"),
                impact="Yüksek",
                description=L(
                    f"{sys_drive} sürücüsünde yalnızca {disk_free_gb:.1f} GB boş alan kalmış (%{disk.percent:.0f} dolu). 'Uygula' ile Windows Depolama Temizliği ayarlarını açarak hızlıca yer açabilirsiniz.",
                    f"Only {disk_free_gb:.1f} GB free remains on {sys_drive} ({disk.percent:.0f}% used). Click Apply to open Windows Storage Sense and free space.",
                ),
                action_type="open_storage",
                target_path=sys_drive,
            )
        )
    elif disk.percent >= 80 or disk_free_gb < 35:
        score -= 10
        findings.append(
            DiagnosticFinding(
                rec_id="find_disk_warn",
                category="Eksik",
                title=L("Boş Disk Alanı Azalıyor", "Free Disk Space Running Low"),
                impact="Orta",
                description=L(
                    f"{sys_drive} sürücüsü %{disk.percent:.0f} dolu ({disk_free_gb:.1f} GB boş). 'Uygula' ile Windows Depolama Temizliği ayarlarını açabilirsiniz.",
                    f"{sys_drive} is {disk.percent:.0f}% full ({disk_free_gb:.1f} GB free). Click Apply to open Windows Storage Sense.",
                ),
                action_type="open_storage",
                target_path=sys_drive,
            )
        )

    # 2. RAM eksikliği / yüksek kullanımı kontrolü
    ram_total_gb = vm.total / (1024**3)
    if vm.percent >= 80:
        score -= 15
        top_names = ", ".join(f"{name} ({mb:.0f} MB)" for name, mb in top_ram[:3])
        findings.append(
            DiagnosticFinding(
                rec_id="find_ram_high",
                category="Eksik",
                title=L("Yüksek RAM Kullanımı Tespit Edildi", "High Memory Usage Detected"),
                impact="Yüksek",
                description=L(
                    f"Bellek kullanımı %{vm.percent:.0f} seviyesinde. En çok RAM kullanan süreçler: {top_names}. 'Uygula' ile Görev Yöneticisi'ni açıp gereksiz uygulamaları kapatabilirsiniz.",
                    f"Memory usage is at {vm.percent:.0f}%. Top consumers: {top_names}. Click Apply to open Task Manager.",
                ),
                action_type="open_taskmgr",
            )
        )
    elif ram_total_gb <= 8.5:
        score -= 6
        findings.append(
            DiagnosticFinding(
                rec_id="find_ram_cap",
                category="Eksik",
                title=L("Sınırlı Fiziksel RAM Kapasitesi", "Limited Physical RAM Capacity"),
                impact="Orta",
                description=L(
                    f"Sistemde toplam {ram_total_gb:.1f} GB RAM bulunuyor. 'Uygula' ile Görev Yöneticisi'ni açarak arka plan bellek kullanımını kontrol edebilirsiniz.",
                    f"This system has {ram_total_gb:.1f} GB total RAM. Click Apply to inspect background memory usage in Task Manager.",
                ),
                action_type="open_taskmgr",
            )
        )

    # 3. Geçici dosya & önbellek fazlalığı
    if total_junk_bytes >= 300 * 1024 * 1024:
        score -= 12 if total_junk_bytes >= 1024**3 else 7
        top_cat = junk_categories[0] if junk_categories else None
        extra_tr = f" En büyük kaynak: {top_cat.name} ({format_bytes(top_cat.total_bytes)})." if top_cat else ""
        extra_en = f" Largest source: {top_cat.name} ({format_bytes(top_cat.total_bytes)})." if top_cat else ""
        findings.append(
            DiagnosticFinding(
                rec_id="find_junk",
                category="Fazlalık",
                title=L(f"Geçici Dosya ve Önbellek Birikimi ({format_bytes(total_junk_bytes)})", f"Temp & Cache Buildup ({format_bytes(total_junk_bytes)})"),
                impact="Yüksek" if total_junk_bytes >= 1024**3 else "Orta",
                description=L(
                    f"Temp ve uygulama önbelleklerinde toplam {total_junk_files:,} dosya ({format_bytes(total_junk_bytes)}) tespit edildi.{extra_tr} 'Uygula' butonuna basarak güvenli önbellek temizliğini başlatabilirsiniz.",
                    f"Found {total_junk_files:,} files ({format_bytes(total_junk_bytes)}) in temp and app caches.{extra_en} Click Apply to run safe cache cleanup.",
                ),
                action_type="clean_cache",
                target_path=top_cat.path if top_cat else tempfile.gettempdir(),
            )
        )

    # 4. Kopya dosya fazlalığı
    if total_dup_files > 0:
        score -= 10 if total_dup_bytes >= 500 * 1024 * 1024 else 5
        findings.append(
            DiagnosticFinding(
                rec_id="find_duplicates",
                category="Fazlalık",
                title=L(
                    f"Yinelenen Dosya Fazlalığı ({total_dup_files} Kopya • {format_bytes(total_dup_bytes)})",
                    f"Duplicate Residual Files ({total_dup_files} Copies • {format_bytes(total_dup_bytes)})",
                ),
                impact="Orta" if total_dup_bytes >= 200 * 1024 * 1024 else "Düşük",
                description=L(
                    f"Kişisel klasörlerinizde birebir aynı içeriğe sahip {len(duplicate_groups)} grup içinde {total_dup_files} fazlalık kopya bulundu. 'Uygula' ile Gereksiz Dosyalar sekmesine geçerek tek tek kontrol edebilirsiniz.",
                    f"Found {total_dup_files} exact duplicate copies across {len(duplicate_groups)} groups. Click Apply to review and safely recycle them.",
                ),
                action_type="goto_duplicates",
            )
        )

    # 5. İndirilenler'de büyük kurulum/arşiv fazlalığı (Yaşam Döngüsü destekli)
    dl_rec_items = [it for it in downloads_lifecycle if it.default_selected]
    dl_inst_old = sum(1 for it in downloads_lifecycle if it.status_key == "installed_old")
    dl_prot_cnt = sum(1 for it in downloads_lifecycle if it.protected)
    if large_dl_count > 0 or dl_rec_items:
        score -= 5
        eff_count = max(large_dl_count, len(downloads_lifecycle))
        eff_bytes = max(large_dl_bytes, sum(it.size_bytes for it in downloads_lifecycle))
        lifecycle_hint = (
            L(
                f" ({len(dl_rec_items)} temizlik önerisi • {dl_inst_old} kurulu eşleşme • {dl_prot_cnt} yeni/proje dosyası korunuyor)",
                f" ({len(dl_rec_items)} recommended • {dl_inst_old} installed match • {dl_prot_cnt} recent/project protected)",
            )
            if downloads_lifecycle
            else ""
        )
        findings.append(
            DiagnosticFinding(
                rec_id="find_large_dl",
                category="Fazlalık",
                title=L(
                    f"İndirilenler Yaşam Döngüsü — Kurulum/Arşiv Dosyaları ({eff_count} Dosya)",
                    f"Downloads Lifecycle — Installers & Archives ({eff_count} Files)",
                ),
                impact="Düşük",
                description=L(
                    f"Downloads klasöründe toplam {format_bytes(eff_bytes)} boyutunda {eff_count} kurulum/arşiv analiz edildi{lifecycle_hint}. Eski ve kurulu eşleşenler Geri Dönüşüm Kutusuna güvenle taşınabilir.",
                    f"Analyzed {eff_count} installer/archive files ({format_bytes(eff_bytes)}) in Downloads{lifecycle_hint}. Old & installed installers can be safely moved to Recycle Bin.",
                ),
                action_type="open_downloads",
                target_path=str(dl_path),
            )
        )

    # 6. Başlangıç uygulamaları fazlalığı
    if len(startup_items) >= 7:
        score -= 8
        sample_names = ", ".join(startup_items[:6])
        findings.append(
            DiagnosticFinding(
                rec_id="find_startup",
                category="Fazlalık",
                title=L(f"Çok Sayıda Başlangıç Uygulaması ({len(startup_items)} Öğe)", f"High Startup App Count ({len(startup_items)} Items)"),
                impact="Orta",
                description=L(
                    f"Windows açılışında otomatik başlayan {len(startup_items)} kayıt tespit edildi (ör. {sample_names}). 'Uygula' ile Windows Başlangıç Uygulamaları ayarlarını açabilirsiniz.",
                    f"Detected {len(startup_items)} startup entries (e.g. {sample_names}). Click Apply to open Windows Startup Apps settings.",
                ),
                action_type="open_startup",
            )
        )

    # 7. Uzun süredir yeniden başlatılmama
    if uptime_hours >= 120:
        score -= 4
        days = uptime_hours / 24.0
        findings.append(
            DiagnosticFinding(
                rec_id="find_uptime",
                category="Eksik",
                title=L(f"Uzun Süredir Yeniden Başlatılmamış ({days:.1f} Gün)", f"Long Uptime Without Restart ({days:.1f} Days)"),
                impact="Düşük",
                description=L(
                    "Sistem uzun süredir açık görünüyor. 'Uygula' ile Windows Update ekranını açıp bekleyen güncellemeleri ve yeniden başlatma durumunu kontrol edebilirsiniz.",
                    "Your PC has been running for several days. Click Apply to check Windows Update and pending restarts.",
                ),
                action_type="open_updates",
            )
        )

    # 8. Geliştirici & Yerel AI Disk Canavarları (salt-okunur rapor)
    if dev_disk_hogs:
        total_hog_bytes = sum(h.total_bytes for h in dev_disk_hogs)
        if total_hog_bytes >= 500 * 1024 * 1024:
            top_hogs_str = ", ".join(
                f"{h.name} ({format_bytes(h.total_bytes)})" for h in dev_disk_hogs[:3]
            )
            top_hog = dev_disk_hogs[0]
            findings.append(
                DiagnosticFinding(
                    rec_id="find_dev_disk_hogs",
                    category="Fazlalık",
                    title=L(f"Geliştirici & AI Disk Alanları ({format_bytes(total_hog_bytes)})", f"Developer & AI Disk Storage ({format_bytes(total_hog_bytes)})"),
                    impact="Orta" if total_hog_bytes >= 3 * 1024**3 else "Düşük",
                    description=L(
                        f"Büyük geliştirici/AI depolama alanları tespit edildi: {top_hogs_str}. Güvenlik gereği otomatik silinmez; {top_hog.hint}",
                        f"Large developer/AI storage areas found: {top_hogs_str}. Report-only for safety; {top_hog.hint}",
                    ),
                    action_type="open_folder",
                    target_path=top_hog.path,
                )
            )

    # 9. Windows Performans Suçluları (Villains) bulgularını ekle
    findings.extend(villain_findings)

    if not findings:
        findings.append(
            DiagnosticFinding(
                rec_id="find_healthy",
                category="Durum",
                title=L("Sisteminiz Dengeli ve Temiz Görünüyor", "Your System Looks Balanced and Clean"),
                impact="İyi",
                description=L(
                    "Kritik bir kaynak eksikliği veya yüksek miktarda gereksiz dosya tespit edilmedi. Düzenli taramalarla bu durumu koruyabilirsiniz.",
                    "No critical resource bottlenecks or heavy clutter detected. Run periodic scans to keep it clean.",
                ),
                action_type="none",
            )
        )

    score = max(15, min(100, score))
    emit(100, "Gerçek sistem taraması tamamlandı.", "Durum: Tarama tamamlandı")

    return ScanResult(
        health_score=score,
        junk_categories=tuple(junk_categories),
        total_junk_bytes=total_junk_bytes,
        total_junk_files=total_junk_files,
        duplicate_groups=tuple(duplicate_groups),
        total_duplicate_files=total_dup_files,
        total_duplicate_bytes=total_dup_bytes,
        metrics=metrics,
        findings=tuple(findings),
        startup_items=tuple(startup_items),
        top_ram_processes=tuple(top_ram),
        large_downloads_count=large_dl_count,
        large_downloads_bytes=large_dl_bytes,
        uptime_hours=uptime_hours,
        dev_disk_hogs=tuple(dev_disk_hogs),
        running_services_count=running_services_count,
        defender_enabled=is_defender_realtime_enabled(),
        villain_count=len(villain_findings),
        downloads_lifecycle=downloads_lifecycle,
    )


def send_to_recycle_bin(paths: List[str]) -> Tuple[int, int, List[str]]:
    """Dosyaları kalıcı silmek yerine Windows Geri Dönüşüm Kutusuna taşır (%100 geri alınabilir)."""
    moved_count = 0
    freed_bytes = 0
    failed: List[str] = []

    if not sys.platform.startswith("win"):
        return 0, 0, list(paths)

    from ctypes import wintypes

    class SHFILEOPSTRUCTW(ctypes.Structure):
        _fields_ = [
            ("hwnd", wintypes.HWND),
            ("wFunc", wintypes.UINT),
            ("pFrom", wintypes.LPCWSTR),
            ("pTo", wintypes.LPCWSTR),
            ("fFlags", ctypes.c_uint16),
            ("fAnyOperationsAborted", wintypes.BOOL),
            ("hNameMappings", ctypes.c_void_p),
            ("lpszProgressTitle", wintypes.LPCWSTR),
        ]

    FO_DELETE = 3
    FOF_SILENT = 0x0004
    FOF_NOCONFIRMATION = 0x0010
    FOF_ALLOWUNDO = 0x0040
    FOF_NOERRORUI = 0x0400
    flags = FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI

    sh_file_op = ctypes.windll.shell32.SHFileOperationW
    sh_file_op.argtypes = [ctypes.POINTER(SHFILEOPSTRUCTW)]
    sh_file_op.restype = ctypes.c_int

    for raw_path in paths:
        p = Path(raw_path)
        if not p.exists():
            continue
        try:
            size_b = p.stat().st_size if p.is_file() else 0
        except OSError:
            size_b = 0

        fileop = SHFILEOPSTRUCTW()
        fileop.hwnd = None
        fileop.wFunc = FO_DELETE
        fileop.pFrom = str(p) + "\0\0"
        fileop.pTo = None
        fileop.fFlags = flags

        res = sh_file_op(ctypes.byref(fileop))
        if res == 0 and not fileop.fAnyOperationsAborted and not p.exists():
            moved_count += 1
            freed_bytes += size_b
        else:
            failed.append(raw_path)

    return moved_count, freed_bytes, failed


def clean_temp_and_caches(categories: Tuple[JunkCategory, ...]) -> Tuple[int, int]:
    """Yalnızca geçici dosya ve önbellek klasörlerindeki kilitli olmayan dosyaları temizler."""
    deleted_files = 0
    freed_bytes = 0

    for category in categories:
        root = Path(category.path)
        if not root.exists() or not root.is_dir():
            continue

        # Önce dosyaları sil, ardından boşalan alt klasörleri temizle
        for dirpath, dirnames, filenames in os.walk(root, topdown=False):
            for fname in filenames:
                fpath = Path(dirpath) / fname
                try:
                    if fpath.is_symlink():
                        continue
                    sz = fpath.stat().st_size
                    fpath.unlink()
                    deleted_files += 1
                    freed_bytes += sz
                except OSError:
                    continue
            for dname in dirnames:
                dpath = Path(dirpath) / dname
                try:
                    dpath.rmdir()
                except OSError:
                    continue

    return deleted_files, freed_bytes


def get_system_specs() -> SystemSpecs:
    """İşlemci, RAM, GPU, Anakart, BIOS, DirectX ve İşletim Sistemi bilgilerini okur."""
    vm = psutil.virtual_memory()
    ram_gb = vm.total / (1024**3)
    cores_phys = psutil.cpu_count(logical=False) or 0
    cores_log = psutil.cpu_count(logical=True) or 1

    cpu_name = _read_reg_str(
        winreg.HKEY_LOCAL_MACHINE if winreg else None,
        r"HARDWARE\DESCRIPTION\System\CentralProcessor\0",
        "ProcessorNameString",
    ) or platform.processor() or "Bilinmeyen İşlemci"
    if cores_phys:
        cpu_display = f"{cpu_name} ({cores_phys}C/{cores_log}T)"
    else:
        cpu_display = cpu_name

    # Anakart & BIOS
    board_mfg = _read_reg_str(
        winreg.HKEY_LOCAL_MACHINE if winreg else None,
        r"HARDWARE\DESCRIPTION\System\BIOS",
        "BaseBoardManufacturer",
    )
    board_prod = _read_reg_str(
        winreg.HKEY_LOCAL_MACHINE if winreg else None,
        r"HARDWARE\DESCRIPTION\System\BIOS",
        "BaseBoardProduct",
    )
    bios_ver = _read_reg_str(
        winreg.HKEY_LOCAL_MACHINE if winreg else None,
        r"HARDWARE\DESCRIPTION\System\BIOS",
        "BIOSVersion",
    )
    bios_date = _read_reg_str(
        winreg.HKEY_LOCAL_MACHINE if winreg else None,
        r"HARDWARE\DESCRIPTION\System\BIOS",
        "BIOSReleaseDate",
    )
    motherboard = " ".join(part for part in (board_mfg, board_prod) if part) or "Tespit Edilemedi"
    bios_display = f"{bios_ver} ({bios_date})" if (bios_ver and bios_date) else (bios_ver or "Bilinmiyor")

    # İşletim Sistemi
    product = _read_reg_str(
        winreg.HKEY_LOCAL_MACHINE if winreg else None,
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "ProductName",
    )
    disp_ver = _read_reg_str(
        winreg.HKEY_LOCAL_MACHINE if winreg else None,
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "DisplayVersion",
    )
    build_str = _read_reg_str(
        winreg.HKEY_LOCAL_MACHINE if winreg else None,
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "CurrentBuildNumber",
    )
    if product and build_str.isdigit() and int(build_str) >= 22000:
        product = product.replace("Windows 10", "Windows 11")
    if product:
        parts = [product]
        if disp_ver:
            parts.append(disp_ver)
        if build_str:
            parts.append(f"(Build {build_str})")
        os_display = " ".join(parts)
    else:
        os_display = f"{platform.system()} {platform.release()}"

    # DirectX Sürümü
    if sys.platform.startswith("win"):
        sys_root = os.environ.get("SystemRoot", r"C:\Windows")
        if os.path.exists(os.path.join(sys_root, "System32", "d3d12.dll")):
            directx_display = "DirectX 12"
        elif os.path.exists(os.path.join(sys_root, "System32", "d3d11.dll")):
            directx_display = "DirectX 11"
        else:
            directx_display = _read_reg_str(
                winreg.HKEY_LOCAL_MACHINE if winreg else None,
                r"SOFTWARE\Microsoft\DirectX",
                "Version",
            ) or "DirectX"
    else:
        directx_display = "N/A"

    # Ekran Kartı (GPU) ve RAM hızı
    gpu_name = "Tespit Edilemedi"
    ram_speed_mhz = ""
    if sys.platform.startswith("win"):
        ps_script = (
            "$g = (Get-CimInstance Win32_VideoController | Select-Object -ExpandProperty Name) -join ', '; "
            "$s = (Get-CimInstance Win32_PhysicalMemory | Select-Object -First 1 -ExpandProperty Speed); "
            "Write-Output \"$g|||$s\""
        )
        ok_ps, out, err_ps = run_hidden_output(["powershell", "-NoProfile", "-Command", ps_script], timeout=4.0)
        if ok_ps and "|||" in out:
            g_part, s_part = out.split("|||", 1)
            if g_part.strip():
                gpu_name = g_part.strip()
            if s_part.strip().isdigit():
                ram_speed_mhz = f" • {s_part.strip()} MHz"
        elif not ok_ps and err_ps:
            _log.debug("GPU/RAM CIM sorgusu tamamlanamadı: %s", err_ps)

    ram_display = f"{ram_gb:.1f} GB{ram_speed_mhz}"

    return SystemSpecs(
        cpu_name=cpu_display,
        ram_total=ram_display,
        gpu_name=gpu_name,
        motherboard=motherboard,
        bios_version=bios_display,
        directx_version=directx_display,
        os_version=os_display,
    )


@dataclass(frozen=True)
class IntegritySummaryItem:
    severity: str  # "ok" | "warn" | "critical" | "info"
    category: str
    headline: str
    detail: str


@dataclass(frozen=True)
class IntegritySummary:
    score: int
    overall_severity: str  # "ok" | "warn" | "critical"
    overall_title: str
    overall_subtitle: str
    sfc_plain_status: str
    recommended_action: str
    plain_items: Tuple[IntegritySummaryItem, ...]
    technical_details: Tuple[str, ...]


@dataclass(frozen=True)
class SystemIntegrityReport:
    checked_files: int
    healthy_files: int
    missing_files: Tuple[str, ...]
    corrupt_files: Tuple[str, ...]
    missing_dirs: Tuple[str, ...]
    cbs_issues: Tuple[str, ...]
    service_warnings: Tuple[str, ...]
    healthy_services: int
    total_services: int
    sfc_ran: bool
    sfc_summary: str
    is_admin: bool


def _simplify_cbs_line(raw_line: str) -> str:
    """Ham CBS.log [SR] satırını teknik zaman damgalarından arındırıp insan diline çevirir."""
    text = str(raw_line or "").strip()
    low = text.lower()
    # Dosya adını yakalamaya çalış (örn. [l:22]"kernel32.dll" veya member file [l:18]'foo.dll')
    m_file = re.search(r'["\']([A-Za-z0-9_.\-]+\.(?:dll|exe|sys|mui|inf|cat|nls|ttf))["\']', text, re.IGNORECASE)
    fname = m_file.group(1) if m_file else ""
    if "cannot repair member file" in low or "repair failed" in low:
        return (
            L(
                f"Windows onarım kaydı: '{fname}' dosyası önceki SFC taramasında onarılamadı.",
                f"Windows repair log: '{fname}' could not be repaired in a previous SFC pass.",
            )
            if fname
            else L(
                "CBS günlüğünde önceki taramada onarılamayan sistem dosyası kaydı bulundu.",
                "CBS log contains a system file that could not be repaired in a prior scan.",
            )
        )
    if "hashes for file member" in low or "do not match actual file" in low:
        return (
            L(
                f"İmza/hash uyuşmazlığı: '{fname}' dosyasının doğrulama özeti eşleşmedi.",
                f"Hash mismatch: verification hash did not match for '{fname}'.",
            )
            if fname
            else L(
                "CBS günlüğünde dosya imza/hash uyuşmazlığı kaydı bulunuyor.",
                "CBS log reports a file hash/signature mismatch.",
            )
        )
    if "corrupt" in low:
        return (
            L(
                f"Bozulma kaydı: '{fname}' için bütünlük uyarısı kaydedilmiş.",
                f"Corruption entry: integrity warning recorded for '{fname}'.",
            )
            if fname
            else L(
                "CBS günlüğünde bozuk sistem dosyası uyarısı tespit edildi.",
                "CBS log contains a corrupted system file warning.",
            )
        )
    return L("CBS sistem bütünlüğü günlüğünde inceleme gerektiren kayıt bulundu.", "CBS integrity log contains an entry requiring review.")


def _simplify_sfc_output(sfc_ran: bool, sfc_summary: str, is_admin: bool) -> Tuple[str, str]:
    """Ham `sfc /verifyonly` çıktısını (severity, tek satırlık sade özet) ikilisine çevirir."""
    low = str(sfc_summary or "").lower()
    if not sfc_ran:
        return (
            "info",
            L(
                "Standart kullanıcı modunda hızlı dosya & CBS kontrolü yapıldı. Tam Microsoft SFC taraması için yönetici onaylı 'sfc /verifyonly' çalıştırabilirsiniz.",
                "Fast read-only file & CBS check completed in standard mode. Run elevated 'sfc /verifyonly' for a full Microsoft SFC verification.",
            ),
        )
    if any(k in low for k in ("did not find any integrity violations", "herhangi bir bütünlük ihlali bulmadı", "bulmadi", "no integrity violations")):
        return (
            "ok",
            L(
                "Microsoft SFC (/verifyonly) hiçbir sistem dosyası bütünlük ihlali bulmadı.",
                "Microsoft SFC (/verifyonly) did not find any integrity violations.",
            ),
        )
    if any(k in low for k in ("found corrupt files", "bozuk dosyalar buldu", "integrity violations", "bütünlük ihlali")):
        return (
            "critical",
            L(
                "Microsoft SFC bozuk veya bütünlüğü bozulmuş sistem dosyaları tespit etti (DISM / SFC onarımı önerilir).",
                "Microsoft SFC detected corrupted system files (DISM / SFC repair recommended).",
            ),
        )
    if any(k in low for k in ("could not perform", "çalıştırılamadı", "gerçekleştiremedi", "access is denied", "error")):
        return (
            "warn",
            L(
                "SFC doğrulaması tamamlanamadı — Windows TrustedInstaller servisini kontrol edip tekrar deneyin.",
                "SFC verification could not complete — check Windows TrustedInstaller service and retry.",
            ),
        )
    return (
        "info",
        L(
            "Microsoft SFC (/verifyonly) tamamlandı — ayrıntılı çıktı Teknik Detaylar bölümünde yer alır.",
            "Microsoft SFC (/verifyonly) finished — raw output is available under Technical Details.",
        ),
    )


def summarize_integrity_report(report: SystemIntegrityReport) -> IntegritySummary:
    """SystemIntegrityReport verisini ve ham CBS.log / SFC çıktılarını tek bakışta anlaşılır,
    çift dilli (TR/EN) özet satırlarına dönüştürür; ham teknik çıktıları ayrı alanda tutar."""
    missing_n = len(report.missing_files) + len(report.missing_dirs)
    corrupt_n = len(report.corrupt_files)
    cbs_n = len(report.cbs_issues)
    svc_warn_n = len(report.service_warnings)
    problem_n = missing_n + corrupt_n

    score = 100 - (missing_n * 15) - (corrupt_n * 15) - (cbs_n * 6) - (svc_warn_n * 5)
    score = max(10, min(100, score))

    sfc_sev, sfc_plain = _simplify_sfc_output(report.sfc_ran, report.sfc_summary, report.is_admin)
    if sfc_sev == "critical":
        score = min(score, 55)

    if score >= 90 and problem_n == 0 and sfc_sev != "critical":
        overall_sev = "ok"
        overall_title = L("Sistem Dosyaları Sağlam", "System Files Healthy")
        overall_sub = L(
            f"{report.healthy_files}/{report.checked_files} çekirdek dosya ve {report.healthy_services}/{report.total_services} kritik servis sorunsuz doğrulandı.",
            f"{report.healthy_files}/{report.checked_files} core files and {report.healthy_services}/{report.total_services} critical services verified healthy.",
        )
        rec_action = L(
            "Herhangi bir onarım gerekmiyor; sistem bütünlüğü temiz görünüyor.",
            "No repair needed; Windows system integrity looks healthy.",
        )
    elif score >= 65 and problem_n == 0:
        overall_sev = "warn"
        overall_title = L("Bazı Uyarılar Tespit Edildi", "Some Warnings Detected")
        overall_sub = L(
            f"Çekirdek dosyalar sağlam, ancak {svc_warn_n} servis uyarısı ve {cbs_n} CBS.log kaydı inceleme bekliyor.",
            f"Core files are intact, with {svc_warn_n} service warning(s) and {cbs_n} CBS.log entry/entries to review.",
        )
        rec_action = L(
            "Tam doğrulama için 'sfc /verifyonly' taraması çalıştırmanız önerilir.",
            "Running an elevated 'sfc /verifyonly' check is recommended for full verification.",
        )
    else:
        overall_sev = "critical"
        overall_title = L("Onarım Önerilir", "Repair Recommended")
        overall_sub = L(
            f"{problem_n} eksik/bozuk çekirdek öğe ve {cbs_n + svc_warn_n} bütünlük/servis uyarısı tespit edildi.",
            f"Detected {problem_n} missing/corrupt core item(s) and {cbs_n + svc_warn_n} integrity/service warning(s).",
        )
        rec_action = L(
            "Yönetici konsolunda önce 'DISM /Online /Cleanup-Image /RestoreHealth', ardından 'sfc /scannow' çalıştırın.",
            "Run 'DISM /Online /Cleanup-Image /RestoreHealth' followed by 'sfc /scannow' in an elevated prompt.",
        )

    plain: List[IntegritySummaryItem] = []
    tech: List[str] = []

    # 1) Çekirdek dosya & klasörler
    if problem_n == 0:
        plain.append(
            IntegritySummaryItem(
                severity="ok",
                category=L("Çekirdek Dosyalar", "Core Files"),
                headline=L(
                    f"Tüm kritik System32 dosyaları sağlam ({report.healthy_files}/{report.checked_files})",
                    f"All critical System32 files verified ({report.healthy_files}/{report.checked_files})",
                ),
                detail=L(
                    "PE/MZ başlıkları ve System32, SysWOW64, WinSxS, drivers, Fonts klasörleri doğrulandı.",
                    "PE/MZ headers and System32, SysWOW64, WinSxS, drivers, and Fonts directories verified.",
                ),
            )
        )
    else:
        sample_names = [Path(p.split(" (")[0]).name for p in (*report.missing_files, *report.corrupt_files, *report.missing_dirs)[:4]]
        plain.append(
            IntegritySummaryItem(
                severity="critical",
                category=L("Eksik / Bozuk Dosya", "Missing / Corrupt"),
                headline=L(
                    f"{problem_n} kritik sistem dosyası/klasörü eksik veya hasarlı",
                    f"{problem_n} critical system file(s)/folder(s) missing or damaged",
                ),
                detail=L(
                    f"Etkilenen öğeler: {', '.join(sample_names)}" + (" ..." if problem_n > 4 else ""),
                    f"Affected items: {', '.join(sample_names)}" + (" ..." if problem_n > 4 else ""),
                ),
            )
        )
        for d in report.missing_dirs:
            tech.append(f"[MISSING_DIR] {d}")
        for f in report.missing_files:
            tech.append(f"[MISSING_FILE] {f}")
        for c in report.corrupt_files:
            tech.append(f"[CORRUPT_FILE] {c}")

    # 2) Kritik Windows servisleri
    if svc_warn_n == 0:
        plain.append(
            IntegritySummaryItem(
                severity="ok",
                category=L("Kritik Servisler", "Core Services"),
                headline=L(
                    f"Tüm kritik Windows servisleri etkin ({report.healthy_services}/{report.total_services})",
                    f"All critical Windows services active ({report.healthy_services}/{report.total_services})",
                ),
                detail=L(
                    "EventLog, CryptSvc, DHCP, DNS, Windows Update, BITS ve TrustedInstaller sağlıklı.",
                    "EventLog, CryptSvc, DHCP, DNS, Windows Update, BITS, and TrustedInstaller are healthy.",
                ),
            )
        )
    else:
        plain.append(
            IntegritySummaryItem(
                severity="warn",
                category=L("Servis Uyarısı", "Service Warning"),
                headline=L(
                    f"{svc_warn_n} kritik Windows servisinde uyarı var ({report.healthy_services}/{report.total_services} etkin)",
                    f"{svc_warn_n} critical Windows service warning(s) ({report.healthy_services}/{report.total_services} active)",
                ),
                detail=" • ".join(report.service_warnings[:2]) + (f" (+{svc_warn_n - 2})" if svc_warn_n > 2 else ""),
            )
        )
        for w in report.service_warnings:
            tech.append(f"[SERVICE] {w}")

    # 3) CBS.log sadeleştirilmiş özeti
    if cbs_n == 0:
        plain.append(
            IntegritySummaryItem(
                severity="ok",
                category="CBS.log",
                headline=L("CBS.log bütünlük günlüğü temiz", "CBS.log integrity log is clean"),
                detail=L(
                    "Son 512 KB CBS kayıtlarında bozuk dosya veya onarım hatası bulunmadı.",
                    "No corrupt-file or repair-failure entries in the latest 512 KB of CBS.log.",
                ),
            )
        )
    else:
        simplified_samples: List[str] = []
        for raw_cbs in report.cbs_issues[:3]:
            s_txt = _simplify_cbs_line(raw_cbs)
            if s_txt not in simplified_samples:
                simplified_samples.append(s_txt)
        plain.append(
            IntegritySummaryItem(
                severity="warn",
                category="CBS.log",
                headline=L(
                    f"CBS.log içinde {cbs_n} bütünlük uyarısı tespit edildi",
                    f"{cbs_n} integrity warning(s) found in CBS.log",
                ),
                detail=" ".join(simplified_samples[:2]),
            )
        )
        for raw_cbs in report.cbs_issues:
            tech.append(f"[CBS] {raw_cbs}")

    # 4) Microsoft SFC özeti
    plain.append(
        IntegritySummaryItem(
            severity=sfc_sev,
            category="Microsoft SFC",
            headline=L("Microsoft SFC (/verifyonly) Durumu", "Microsoft SFC (/verifyonly) Status"),
            detail=sfc_plain,
        )
    )
    if report.sfc_summary:
        tech.append(f"[SFC] {report.sfc_summary}")

    return IntegritySummary(
        score=score,
        overall_severity=overall_sev,
        overall_title=overall_title,
        overall_subtitle=overall_sub,
        sfc_plain_status=sfc_plain,
        recommended_action=rec_action,
        plain_items=tuple(plain),
        technical_details=tuple(tech),
    )


CRITICAL_SYSTEM32_FILES: Tuple[str, ...] = (
    "ntoskrnl.exe",
    "kernel32.dll",
    "ntdll.dll",
    "user32.dll",
    "gdi32.dll",
    "advapi32.dll",
    "shell32.dll",
    "cmd.exe",
    "svchost.exe",
    "winlogon.exe",
    "services.exe",
    "lsass.exe",
    "csrss.exe",
    "d3d12.dll",
    "d3d11.dll",
    "dxgi.dll",
    "ucrtbase.dll",
    "vcruntime140.dll",
    "msvcp140.dll",
    "netapi32.dll",
    "ws2_32.dll",
    "crypt32.dll",
    "ole32.dll",
    "comctl32.dll",
    "wininet.dll",
    "sfc.exe",
    "dism.exe",
    "taskmgr.exe",
    "dwm.exe",
    "msiexec.exe",
)

CRITICAL_WINDOWS_SERVICES: Tuple[Tuple[str, str], ...] = (
    ("EventLog", "Windows Olay Günlüğü"),
    ("CryptSvc", "Şifreleme Hizmetleri"),
    ("Dhcp", "DHCP İstemcisi"),
    ("Dnscache", "DNS İstemcisi"),
    ("wuauserv", "Windows Update"),
    ("BITS", "Arka Plan Akıllı Aktarım (BITS)"),
    ("TrustedInstaller", "Windows Modül Yükleyicisi"),
)


def is_windows_admin() -> bool:
    if not sys.platform.startswith("win"):
        return False
    try:
        return bool(ctypes.windll.shell32.IsUserAnAdmin())
    except Exception:
        return False


def launch_elevated_sfc_verify() -> bool:
    """Standart Windows UAC onayı ile yönetici konsolunda salt-okunur `sfc /verifyonly` başlatır."""
    if not sys.platform.startswith("win"):
        return False
    try:
        rc = ctypes.windll.shell32.ShellExecuteW(
            None,
            "runas",
            "cmd.exe",
            '/k "echo Core Optimizer - Windows Sistem Dosyasi Dogrulama (Salt-Okunur) && sfc /verifyonly"',
            None,
            1,
        )
        return int(rc) > 32
    except Exception:
        return False


def _read_recent_cbs_issues(cbs_path: Path, max_tail_bytes: int = 512_000) -> List[str]:
    issues: List[str] = []
    if not cbs_path.exists():
        return issues

    try:
        file_size = cbs_path.stat().st_size
        with cbs_path.open("rb") as f:
            if file_size > max_tail_bytes:
                f.seek(file_size - max_tail_bytes)
            chunk = f.read().decode("utf-8", errors="ignore")

        keywords = (
            "cannot repair member file",
            "hashes for file member",
            "corrupt",
            "do not match actual file",
            "repair failed",
        )
        for line in chunk.splitlines():
            if "[SR]" not in line:
                continue
            low = line.lower()
            if any(k in low for k in keywords):
                cleaned = line.strip()
                if cleaned and cleaned not in issues:
                    issues.append(cleaned)
    except OSError:
        pass

    return issues[-15:]


def run_windows_integrity_scan(progress_cb: Optional[ProgressCallback] = None) -> SystemIntegrityReport:
    """Windows sistem dosyalarını, klasörlerini, CBS günlüğünü ve kritik servisleri salt-okunur inceler."""
    def emit(pct: int, msg: str, status: str) -> None:
        if progress_cb is not None:
            progress_cb(pct, msg, status)

    win_root = Path(os.environ.get("SystemRoot", r"C:\Windows"))
    sys32 = win_root / "System32"
    admin = is_windows_admin()

    emit(15, "Kritik Windows sistem klasörleri kontrol ediliyor...", "Durum: Sistem klasörleri taranıyor")
    expected_dirs = [
        sys32,
        sys32 / "drivers",
        win_root / "SysWOW64",
        win_root / "WinSxS",
        win_root / "Fonts",
        win_root / "Logs" / "CBS",
    ]
    missing_dirs: List[str] = [str(d) for d in expected_dirs if not d.exists()]

    emit(40, "Çekirdek Windows DLL ve EXE dosyaları (PE imzası) doğrulanıyor...", "Durum: Çekirdek dosyalar taranıyor")
    missing_files: List[str] = []
    corrupt_files: List[str] = []
    healthy_files = 0

    for fname in CRITICAL_SYSTEM32_FILES:
        fpath = sys32 / fname
        if not fpath.exists():
            missing_files.append(str(fpath))
            continue
        try:
            st = fpath.stat()
            if st.st_size == 0:
                corrupt_files.append(f"{fpath} (0 byte — boş dosya)")
                continue
            with fpath.open("rb") as f:
                header = f.read(2)
            if header != b"MZ":
                corrupt_files.append(f"{fpath} (Geçersiz PE/MZ başlığı)")
            else:
                healthy_files += 1
        except PermissionError:
            # Korumalı sistem dosyası mevcut ancak erişim kısıtlı -> sağlam kabul edilir
            healthy_files += 1
        except OSError as exc:
            corrupt_files.append(f"{fpath} (Okuma hatası: {exc})")

    emit(65, "CBS.log sistem bütünlüğü kayıtları inceleniyor...", "Durum: CBS günlükleri taranıyor")
    cbs_issues = _read_recent_cbs_issues(win_root / "Logs" / "CBS" / "CBS.log")

    emit(82, "Kritik Windows servislerinin durumu kontrol ediliyor...", "Durum: Servisler inceleniyor")
    service_warnings: List[str] = []
    healthy_services = 0
    if sys.platform.startswith("win"):
        for svc_name, display_name in CRITICAL_WINDOWS_SERVICES:
            try:
                svc = psutil.win_service_get(svc_name)
                status = svc.status()
                start_type = svc.start_type()
                if start_type == "disabled":
                    service_warnings.append(
                        f"{display_name} ({svc_name}): Devre dışı bırakılmış (start_type=disabled)"
                    )
                else:
                    healthy_services += 1
                    if svc_name in ("EventLog", "CryptSvc", "Dnscache") and status != "running":
                        service_warnings.append(
                            f"{display_name} ({svc_name}): Şu an çalışmıyor (durum: {status})"
                        )
            except Exception:
                service_warnings.append(f"{display_name} ({svc_name}): Servis bulunamadı")

    sfc_ran = False
    sfc_summary = L(
        "Standart kullanıcı modunda çalıştı. Tam Microsoft SFC doğrulaması için 'Derin SFC /verifyonly (Yönetici)' butonunu kullanabilirsiniz.",
        "Ran in standard user mode. Use the elevated 'sfc /verifyonly' button for a full Microsoft SFC verification.",
    )
    if admin and sys.platform.startswith("win"):
        emit(90, "Yönetici yetkisi tespit edildi — `sfc /verifyonly` çalıştırılıyor...", "Durum: SFC doğrulaması çalışıyor")
        try:
            proc = subprocess.run(
                ["sfc", "/verifyonly"],
                capture_output=True,
                timeout=180,
                startupinfo=hidden_startupinfo(),
                creationflags=subprocess.CREATE_NO_WINDOW,
            )
            raw_out = proc.stdout.decode("utf-16le", errors="ignore").strip()
            if not raw_out:
                raw_out = proc.stdout.decode("utf-8", errors="ignore").strip()
            sfc_ran = True
            sfc_summary = raw_out or f"sfc /verifyonly tamamlandı (çıkış kodu: {proc.returncode})."
        except Exception as exc:
            sfc_summary = f"sfc /verifyonly çalıştırılamadı: {exc}"

    emit(100, "Windows sistem dosyaları incelemesi tamamlandı.", "Durum: Sistem dosyaları incelendi")

    return SystemIntegrityReport(
        checked_files=len(CRITICAL_SYSTEM32_FILES),
        healthy_files=healthy_files,
        missing_files=tuple(missing_files),
        corrupt_files=tuple(corrupt_files),
        missing_dirs=tuple(missing_dirs),
        cbs_issues=tuple(cbs_issues),
        service_warnings=tuple(service_warnings),
        healthy_services=healthy_services,
        total_services=len(CRITICAL_WINDOWS_SERVICES),
        sfc_ran=sfc_ran,
        sfc_summary=sfc_summary,
        is_admin=admin,
    )


@dataclass(frozen=True)
class DriverInfo:
    device_name: str
    category: str
    provider: str
    version: str
    driver_date: str
    age_days: int
    age_label: str
    status: str  # "Eski" | "Kontrol" | "Güncel"
    priority: int  # 0 = yüksek öncelik (GPU/Ağ/Ses), 1 = normal
    official_url: str = ""
    official_label: str = ""
    official_hint: str = ""
    status_label: str = ""


@dataclass(frozen=True)
class DriverScanReport:
    drivers: Tuple[DriverInfo, ...]
    outdated_count: int
    check_count: int
    uptodate_count: int
    total_count: int
    scan_warning: str = ""


_DRIVER_CLASS_TR: Dict[str, Tuple[str, int]] = {
    "DISPLAY": ("Ekran Kartı (GPU)", 0),
    "NET": ("Ağ Bağdaştırıcısı", 0),
    "MEDIA": ("Ses & Medya", 0),
    "BLUETOOTH": ("Bluetooth", 0),
    "SCSIADAPTER": ("Depolama Denetleyici", 0),
    "DISKDRIVE": ("Disk Sürücüsü", 0),
    "USB": ("USB Denetleyici", 1),
    "HIDCLASS": ("Klavye / Fare / HID", 1),
    "SYSTEM": ("Yonga Seti / Sistem", 1),
    "MONITOR": ("Monitör", 1),
    "CAMERA": ("Kamera", 1),
    "IMAGE": ("Görüntüleme", 1),
    "AUDIOENDPOINT": ("Ses Çıkışı", 1),
    "HDC": ("IDE / SATA Denetleyici", 1),
    "PORTS": ("Bağlantı Noktası", 1),
}

_SKIP_DRIVER_CLASSES = {
    "PRINTQUEUE",
    "VOLUME",
    "SOFTWARECOMPONENT",
    "SWDEVICE",
    "SOFTWAREDEVICE",
    "WPD",
    "VOLUMESNAPSHOT",
}


def _format_age(days: int) -> str:
    if days < 30:
        d = max(1, days)
        return L(f"{d} gün", f"{d}d")
    if days < 365:
        months = max(1, round(days / 30.0))
        return L(f"{months} ay", f"{months} mo")
    years = days / 365.25
    return L(f"{years:.1f} yıl", f"{years:.1f} yr")


def _driver_status_label(status: str) -> str:
    if status == "Eski":
        return L("Eski", "Outdated")
    if status == "Kontrol":
        return L("Kontrol", "Check")
    return L("Güncel", "Up to Date")


def _driver_category_label(dev_class: str) -> Tuple[str, int]:
    en_map: Dict[str, str] = {
        "DISPLAY": "Graphics (GPU)",
        "NET": "Network Adapter",
        "MEDIA": "Audio & Media",
        "BLUETOOTH": "Bluetooth",
        "SCSIADAPTER": "Storage Controller",
        "DISKDRIVE": "Disk Drive",
        "USB": "USB Controller",
        "HIDCLASS": "Keyboard / Mouse / HID",
        "SYSTEM": "Chipset / System",
        "MONITOR": "Monitor",
        "CAMERA": "Camera",
        "IMAGE": "Imaging",
        "AUDIOENDPOINT": "Audio Endpoint",
        "HDC": "IDE / SATA Controller",
        "PORTS": "Ports",
    }
    tr_name, prio = _DRIVER_CLASS_TR.get(dev_class, (dev_class or L("Donanım", "Hardware"), 2))
    en_name = en_map.get(dev_class, dev_class or "Hardware")
    return L(tr_name, en_name), prio


def run_driver_scan(progress_cb: Optional[ProgressCallback] = None, motherboard: str = "") -> DriverScanReport:
    """Windows kurulu donanım sürücülerini salt-okunur tarar ve güncel olmayanları listeler."""
    def emit(pct: int, msg: str, status: str) -> None:
        if progress_cb is not None:
            progress_cb(pct, msg, status)

    emit(15, L("Windows PnP imzalı sürücü listesi sorgulanıyor...", "Querying Windows signed PnP drivers..."), L("Durum: Sürücüler taranıyor", "Status: Scanning drivers"))

    raw_items: List[Dict[str, object]] = []
    scan_warning = ""
    if sys.platform.startswith("win"):
        ps = (
            "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; "
            "Get-CimInstance Win32_PnPSignedDriver | "
            "Where-Object { $_.DeviceName -and $_.DriverDate } | "
            "Select-Object DeviceName, DeviceClass, DriverVersion, "
            "@{N='DriverDateIso';E={$_.DriverDate.ToString('yyyy-MM-dd')}}, "
            "Manufacturer, DriverProviderName | "
            "ConvertTo-Json -Compress"
        )
        ok_drv, out, err_drv = run_hidden_output(["powershell", "-NoProfile", "-Command", ps], timeout=20.0)
        if not ok_drv and err_drv:
            _log.warning("PnP sürücü taraması başarısız: %s", err_drv)
            scan_warning = L(
                f"Windows sürücü sorgusu kısmen tamamlanamadı: {err_drv}",
                f"Windows driver query could not complete: {err_drv}",
            )
        if ok_drv and out:
            try:
                parsed = json.loads(out)
                if isinstance(parsed, dict):
                    raw_items = [parsed]
                elif isinstance(parsed, list):
                    raw_items = parsed
            except json.JSONDecodeError as exc:
                _log.warning("PnP sürücü JSON ayrıştırılamadı: %s", exc)
                scan_warning = L(
                    "Sürücü listesi yanıtı ayrıştırılamadı; lütfen taramayı tekrar deneyin.",
                    "Could not parse driver scan response; please retry the scan.",
                )

    emit(65, L("Sürücü tarihleri ve sürümleri analiz ediliyor...", "Analyzing driver dates and versions..."), L("Durum: Güncellik kontrol ediliyor", "Status: Checking freshness"))

    today = date.today()
    seen: set[Tuple[str, str]] = set()
    drivers: List[DriverInfo] = []

    for item in raw_items:
        dev_name = str(item.get("DeviceName") or "").strip()
        dev_class = str(item.get("DeviceClass") or "").strip().upper()
        version = str(item.get("DriverVersion") or L("Bilinmiyor", "Unknown")).strip()
        date_iso = str(item.get("DriverDateIso") or "").strip()
        provider = str(item.get("DriverProviderName") or item.get("Manufacturer") or L("Bilinmiyor", "Unknown")).strip()

        if not dev_name or not date_iso:
            continue
        if dev_class in _SKIP_DRIVER_CLASSES:
            continue
        # Windows'un dahili sentetik 2006-06-21 inbox sürücülerini yanlış alarm vermemesi için hariç tut
        if date_iso == "2006-06-21" and "microsoft" in provider.lower():
            continue
        if "wan miniport" in dev_name.lower():
            continue

        dedup_key = (dev_name.lower(), version.lower())
        if dedup_key in seen:
            continue
        seen.add(dedup_key)

        try:
            d_obj = datetime.strptime(date_iso, "%Y-%m-%d").date()
            age_days = max(0, (today - d_obj).days)
        except ValueError:
            age_days = 0

        if age_days >= 730:
            status = "Eski"
        elif age_days >= 365:
            status = "Kontrol"
        else:
            status = "Güncel"

        category, priority = _driver_category_label(dev_class)
        off_url, off_label, off_hint = resolve_official_driver_source(
            provider=provider,
            device_name=dev_name,
            category=category,
            motherboard=motherboard,
        )
        drivers.append(
            DriverInfo(
                device_name=dev_name,
                category=category,
                provider=provider,
                version=version,
                driver_date=date_iso,
                age_days=age_days,
                age_label=_format_age(age_days),
                status=status,
                priority=priority,
                official_url=off_url,
                official_label=off_label,
                official_hint=off_hint,
                status_label=_driver_status_label(status),
            )
        )

    # Önce eski/kontrol gerekenler, sonra yüksek öncelikli (GPU/Ağ/Ses), sonra en eski tarihli en üstte
    status_order = {"Eski": 0, "Kontrol": 1, "Güncel": 2}
    drivers.sort(key=lambda d: (status_order[d.status], d.priority, -d.age_days, d.device_name.lower()))

    outdated_n = sum(1 for d in drivers if d.status == "Eski")
    check_n = sum(1 for d in drivers if d.status == "Kontrol")
    uptodate_n = sum(1 for d in drivers if d.status == "Güncel")

    emit(100, L("Sürücü güncellik taraması tamamlandı.", "Driver freshness scan complete."), L("Durum: Sürücüler tarandı", "Status: Drivers scanned"))

    return DriverScanReport(
        drivers=tuple(drivers),
        outdated_count=outdated_n,
        check_count=check_n,
        uptodate_count=uptodate_n,
        total_count=len(drivers),
        scan_warning=scan_warning,
    )


def _asus_board_download_url(motherboard: str) -> Optional[str]:
    low = motherboard.lower()
    if "prime b450m-a ii" in low:
        return "https://www.asus.com/motherboards-components/motherboards/prime/prime-b450m-a-ii/helpdesk_download/"
    if "asus" in low:
        return "https://www.asus.com/support/download-center/"
    return None


def resolve_official_driver_source(
    provider: str = "",
    device_name: str = "",
    category: str = "",
    motherboard: str = "",
) -> Tuple[str, str, str]:
    """Üretici ve cihaz türüne göre (resmi_url, kısa_etiket, kısa_açıklama) üçlüsünü çift dilli döndürür."""
    haystack = f"{provider} {device_name} {category}".lower()

    # NVIDIA
    if any(k in haystack for k in ("nvidia", "geforce", "rtx", "gtx", "quadro")):
        return (
            "https://www.nvidia.com/en-us/drivers/",
            L("NVIDIA Resmi Sürücü Merkezi", "NVIDIA Official Drivers"),
            L("GeForce Game Ready / Studio ekran kartı sürücüleri", "Official GeForce Game Ready / Studio GPU drivers"),
        )

    # AMD
    if any(k in haystack for k in ("advanced micro devices", "amd", "ryzen", "radeon")):
        if any(k in haystack for k in ("radeon", "gpu", "display", "ekran", "graphics")):
            return (
                "https://www.amd.com/en/products/software/adrenalin.html",
                L("AMD Adrenalin GPU İndirme", "AMD Adrenalin GPU Downloads"),
                L("Resmi AMD Radeon ekran kartı sürücüsü", "Official AMD Radeon graphics driver"),
            )
        return (
            "https://www.amd.com/en/support/download/drivers.html",
            L("AMD Chipset & Sürücü Merkezi", "AMD Chipset & Drivers"),
            L("Resmi AMD Ryzen yonga seti ve sistem sürücüleri", "Official AMD Ryzen chipset & platform drivers"),
        )

    # Realtek
    if "realtek" in haystack:
        if any(k in haystack for k in ("audio", "ses", "sound", "media")):
            return (
                "https://www.realtek.com/Download/List?cate_id=593",
                L("Realtek HD Audio Resmi İndirme", "Realtek HD Audio Official"),
                L("Resmi Realtek ses kodek sürücü listesi", "Official Realtek audio codec driver list"),
            )
        if any(k in haystack for k in ("gbe", "ethernet", "lan", "pcie", "ağ", "net", "wifi", "wi-fi", "wireless")):
            return (
                "https://www.realtek.com/Download/List?cate_id=584",
                L("Realtek Ağ / LAN Resmi İndirme", "Realtek Network / LAN Official"),
                L("Resmi Realtek Ethernet & PCIe ağ sürücüleri", "Official Realtek Ethernet & PCIe network drivers"),
            )
        return (
            "https://www.realtek.com/Download/Index",
            L("Realtek Resmi İndirme Merkezi", "Realtek Official Downloads"),
            L("Resmi Realtek donanım sürücü portalı", "Official Realtek hardware driver portal"),
        )

    # Logitech / Logi
    if any(k in haystack for k in ("logitech", "logi ")):
        if "c310" in haystack:
            return (
                "https://support.logi.com/hc/en-us/articles/360024325833--Downloads-HD-Webcam-C310",
                L("Logitech C310 Resmi İndirme", "Logitech C310 Official"),
                L("HD Webcam C310 resmi yazılım ve sürücüsü", "Official HD Webcam C310 software & driver"),
            )
        if "c920" in haystack:
            return (
                "https://support.logi.com/hc/en-us/articles/360024692954--Downloads-HD-Pro-Webcam-C920",
                L("Logitech C920 Resmi İndirme", "Logitech C920 Official"),
                L("HD Pro Webcam C920 resmi sürücüsü", "Official HD Pro Webcam C920 driver"),
            )
        if "c922" in haystack:
            return (
                "https://support.logi.com/hc/en-us/articles/360024694994--Downloads-C922-Pro-Stream-Webcam",
                L("Logitech C922 Resmi İndirme", "Logitech C922 Official"),
                L("C922 Pro Stream Webcam resmi sürücüsü", "Official C922 Pro Stream Webcam driver"),
            )
        if any(k in haystack for k in ("webcam", "camera", "kamera", "brio")):
            return (
                "https://www.logitech.com/en-us/software/logi-tune.html",
                L("Logi Tune Resmi Kamera İndirme", "Logi Tune Official Camera"),
                L("Logitech web kameraları için resmi Logi Tune", "Official Logi Tune utility for webcams"),
            )
        if any(k in haystack for k in ("g hub", "gaming", "g pro", "g102", "g203", "g305", "g502", "g435", "g733")):
            return (
                "https://www.logitechg.com/en-us/innovation/g-hub.html",
                L("Logitech G HUB Resmi İndirme", "Logitech G HUB Official"),
                L("Logitech G oyuncu ekipmanları resmi yazılımı", "Official Logitech G gaming gear software"),
            )
        return (
            "https://www.logitech.com/en-us/software/logi-options-plus.html",
            L("Logi Options+ Resmi İndirme", "Logi Options+ Official"),
            L("Logitech çevre birimleri için resmi yazılım", "Official Logitech peripherals software"),
        )

    # Intel
    if "intel" in haystack:
        if any(k in haystack for k in ("wi-fi", "wifi", "wireless", "ax200", "ax201", "ax210", "ax211", "be200", "bluetooth")):
            return (
                "https://www.intel.com/content/www/us/en/download-center/home.html",
                L("Intel Wi-Fi & Bluetooth İndirme", "Intel Wi-Fi & Bluetooth Downloads"),
                L("Resmi Intel kablosuz ağ ve Bluetooth sürücüleri", "Official Intel wireless & Bluetooth drivers"),
            )
        return (
            "https://www.intel.com/content/www/us/en/support/detect.html",
            L("Intel Resmi Sürücü Yardımcısı", "Intel Driver & Support Assistant"),
            L("Intel grafik, yonga seti ve ağ sürücülerini otomatik doğrular", "Official Intel graphics, chipset & network updater"),
        )

    # Anakart & OEM üreticileri
    if "asus" in haystack:
        board_url = _asus_board_download_url(motherboard)
        return (
            board_url or "https://www.asus.com/support/download-center/",
            L("ASUS Resmi İndirme Merkezi", "ASUS Official Download Center"),
            L("Anakart BIOS, yonga seti, ses ve ağ sürücüleri", "Official motherboard BIOS, chipset, audio & LAN drivers"),
        )

    if any(k in haystack for k in ("msi", "micro-star")):
        return (
            "https://www.msi.com/support/download",
            L("MSI Resmi İndirme Merkezi", "MSI Official Downloads"),
            L("Resmi MSI anakart ve donanım sürücü sayfası", "Official MSI motherboard & hardware driver page"),
        )

    if "gigabyte" in haystack:
        return (
            "https://www.gigabyte.com/Support",
            L("Gigabyte Resmi Destek Merkezi", "Gigabyte Official Support"),
            L("Resmi Gigabyte sürücü ve BIOS indirme sayfası", "Official Gigabyte drivers & BIOS downloads"),
        )

    if "asrock" in haystack:
        return (
            "https://www.asrock.com/support/index.asp",
            L("ASRock Resmi Destek Merkezi", "ASRock Official Support"),
            L("Resmi ASRock anakart sürücü indirme sayfası", "Official ASRock motherboard drivers"),
        )

    if "lenovo" in haystack:
        return (
            "https://pcsupport.lenovo.com/",
            L("Lenovo Resmi Sürücü Desteği", "Lenovo Official PC Support"),
            L("Resmi Lenovo cihaz sürücüleri ve güncellemeleri", "Official Lenovo device drivers & updates"),
        )

    if any(k in haystack for k in ("hewlett-packard", "hp inc", "hp ")):
        return (
            "https://support.hp.com/drivers",
            L("HP Resmi Sürücü İndirme", "HP Official Drivers"),
            L("Resmi HP yazılım ve donanım sürücü portalı", "Official HP software & hardware drivers"),
        )

    if "dell" in haystack:
        return (
            "https://www.dell.com/support/home/en-us/drivers",
            L("Dell Resmi Sürücü Desteği", "Dell Official Drivers"),
            L("Resmi Dell sürücü ve firmware indirme sayfası", "Official Dell drivers & firmware"),
        )

    if "corsair" in haystack:
        return (
            "https://www.corsair.com/us/en/s/downloads",
            L("Corsair Resmi İndirme", "Corsair Official Downloads"),
            L("Corsair iCUE ve resmi donanım yazılımları", "Official Corsair iCUE & hardware software"),
        )

    if "razer" in haystack:
        return (
            "https://www.razer.com/drivers",
            L("Razer Resmi Sürücü İndirme", "Razer Official Drivers"),
            L("Razer Synapse ve çevre birimi sürücüleri", "Official Razer Synapse & peripheral drivers"),
        )

    if "steelseries" in haystack:
        return (
            "https://steelseries.com/gg/downloads",
            L("SteelSeries GG Resmi İndirme", "SteelSeries GG Official"),
            L("SteelSeries ekipmanları için resmi GG yazılımı", "Official SteelSeries GG software"),
        )

    if "hyperx" in haystack:
        return (
            "https://support.hyperx.com/",
            L("HyperX Resmi Destek", "HyperX Official Support"),
            L("HyperX NGENUITY ve donanım sürücüleri", "Official HyperX NGENUITY & device drivers"),
        )

    if "tp-link" in haystack:
        return (
            "https://www.tp-link.com/support/download/",
            L("TP-Link Resmi İndirme", "TP-Link Official Downloads"),
            L("Resmi TP-Link ağ adaptörü sürücüleri", "Official TP-Link network adapter drivers"),
        )

    if "samsung" in haystack:
        return (
            "https://semiconductor.samsung.com/consumer-storage/support/tools/",
            L("Samsung SSD & Magician İndirme", "Samsung SSD & Magician"),
            L("Resmi Samsung NVMe sürücüsü ve Magician aracı", "Official Samsung NVMe driver & Magician utility"),
        )

    if any(k in haystack for k in ("western digital", "wdc", "sandisk")):
        return (
            "https://support-en.wd.com/app/products/downloads/softwaredownloads",
            L("Western Digital Resmi İndirme", "Western Digital Official"),
            L("Resmi WD / SanDisk SSD yazılım ve firmware araçları", "Official WD / SanDisk SSD software & firmware"),
        )

    if any(k in haystack for k in ("mediatek", "qualcomm", "atheros", "broadcom")):
        return (
            "https://www.catalog.update.microsoft.com/Home.aspx",
            L("Microsoft Update Catalog (Kablosuz/Ağ)", "Microsoft Update Catalog (Wireless/Net)"),
            L("Üretici imzalı resmi Windows ağ/Bluetooth paketleri", "Vendor-signed official Windows network/Bluetooth packages"),
        )

    # Dahili anakart/ses/sistem aygıtları için doğrudan anakartın resmi sürücü indirme sayfası
    board_url = _asus_board_download_url(motherboard)
    if board_url:
        return (
            board_url,
            L("Anakart Resmi Sürücü İndirme", "Motherboard Official Drivers"),
            L("Anakart üreticisinin resmi sürücü destek sayfası", "Official motherboard vendor support page"),
        )

    return (
        "https://www.catalog.update.microsoft.com/Home.aspx",
        L("Microsoft Update Catalog (Resmi)", "Microsoft Update Catalog (Official)"),
        L("Windows imzalı resmi donanım sürücü arşivi", "Official Microsoft signed hardware driver catalog"),
    )


def get_official_driver_url(drv: Any, motherboard: str = "") -> Tuple[str, str]:
    """Sürücünün üreticisine ve modeline göre arama sayfası yerine doğrudan resmi indirme sayfasını (url, etiket) döndürür."""
    if isinstance(drv, DriverInfo):
        url, label, _ = resolve_official_driver_source(
            provider=drv.provider,
            device_name=drv.device_name,
            category=drv.category,
            motherboard=motherboard,
        )
        return (url, label)
    # Geriye dönük uyumluluk: (provider_str, device_name_str) şeklinde çağrılırsa da hatasız çalışır
    url, label, _ = resolve_official_driver_source(
        provider=str(drv or ""),
        device_name=str(motherboard or ""),
    )
    return (url, label)
