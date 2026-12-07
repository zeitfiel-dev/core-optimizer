from __future__ import annotations

import json
import os
import re
import shutil
import subprocess
import sys
import threading
import time
from dataclasses import dataclass
from datetime import datetime
from pathlib import Path
from typing import Any, Dict, List, Optional, Tuple

from i18n import L
from scanner import DiskCleanupItem, format_bytes
from win_system_helpers import (
    POWER_BALANCED,
    POWER_HIGH,
    POWER_SAVER,
    apply_windows_dns,
    get_active_power_scheme as _shared_get_active_power_scheme,
    get_app_data_dir,
    get_logger,
    read_hkcu_dword as _read_hkcu_dword,
    read_hkcu_str as _read_hkcu_str,
    set_active_power_scheme,
    write_hkcu_dword as _write_hkcu_dword,
    write_hkcu_str as _write_hkcu_str,
)

if sys.platform.startswith("win"):
    import winreg
else:
    winreg = None  # type: ignore[assignment]

_log = get_logger("backup_manager")
_BACKUP_STORE_LOCK = threading.RLock()


@dataclass(frozen=True)
class BackupSnapshot:
    snapshot_id: str
    created_at: str
    label: str
    capsule_id: str
    before_state: Dict[str, Any]
    changes_summary: Tuple[str, ...]
    reverted: bool = False


@dataclass(frozen=True)
class RecycleLogEntry:
    entry_id: str
    created_at: str
    source_label: str
    file_count: int
    total_bytes: int
    sample_files: Tuple[str, ...]


@dataclass(frozen=True)
class DiskCleanupBackup:
    batch_id: str
    created_at: str
    label: str
    categories: Tuple[str, ...]
    file_count: int
    total_bytes: int
    skipped_locked: int = 0
    reverted: bool = False
    purged: bool = False


def _get_backup_store_path() -> Path:
    return get_app_data_dir() / "backups.json"


def _load_raw_store() -> Dict[str, Any]:
    with _BACKUP_STORE_LOCK:
        path = _get_backup_store_path()
        if not path.exists():
            return {"snapshots": [], "recycle_logs": [], "cleanup_backups": []}
        try:
            with path.open("r", encoding="utf-8") as f:
                data = json.load(f)
                if isinstance(data, dict):
                    data.setdefault("snapshots", [])
                    data.setdefault("recycle_logs", [])
                    data.setdefault("cleanup_backups", [])
                    return data
                _log.warning("backups.json geçersiz kök tip içeriyor: %s", type(data).__name__)
        except Exception as exc:
            _log.error("backups.json okunamadı (%s): %s", path, exc)
        return {"snapshots": [], "recycle_logs": [], "cleanup_backups": []}


def _save_raw_store(data: Dict[str, Any]) -> Tuple[bool, str]:
    with _BACKUP_STORE_LOCK:
        path = _get_backup_store_path()
        tmp = path.with_suffix(".json.tmp")
        try:
            data["snapshots"] = list(data.get("snapshots", []))[:25]
            data["recycle_logs"] = list(data.get("recycle_logs", []))[:30]
            data["cleanup_backups"] = list(data.get("cleanup_backups", []))[:15]
            with tmp.open("w", encoding="utf-8") as f:
                json.dump(data, f, ensure_ascii=False, indent=2)
            os.replace(str(tmp), str(path))
            return True, ""
        except Exception as exc:
            _log.error("backups.json yazılamadı (%s): %s", path, exc)
            try:
                if tmp.exists():
                    tmp.unlink()
            except OSError:
                pass
            return False, str(exc)


def _get_cleanup_vault_dir() -> Path:
    base = _get_backup_store_path().parent / "cleanup_restore"
    base.mkdir(parents=True, exist_ok=True)
    return base


def _get_active_power_scheme() -> Tuple[str, str]:
    return _shared_get_active_power_scheme(
        fallback_guid=POWER_BALANCED,
        fallback_name=L("Dengeli", "Balanced"),
    )


def capture_windows_settings_state() -> Dict[str, Any]:
    """Değişiklik öncesi canlı Windows optimizasyon ayarlarının tam yedeğini okur."""
    power_guid, power_name = _get_active_power_scheme()
    return {
        "power_guid": power_guid,
        "power_name": power_name,
        "game_mode": _read_hkcu_dword(r"Software\Microsoft\GameBar", "AutoGameModeEnabled", default=1),
        "game_dvr": _read_hkcu_dword(r"System\GameConfigStore", "GameDVR_Enabled", default=1),
        "app_capture": _read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
            "AppCaptureEnabled",
            default=1,
        ),
        "transparency": _read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            "EnableTransparency",
            default=1,
        ),
        "min_animate": _read_hkcu_str(r"Control Panel\Desktop\WindowMetrics", "MinAnimate", default="1"),
    }


def create_backup_snapshot(
    label: str,
    capsule_id: str = "manual",
    before_state: Optional[Dict[str, Any]] = None,
    changes_summary: Optional[List[str]] = None,
) -> BackupSnapshot:
    """Yeni bir geri alınabilir sistem ayar snapshot'ı kaydeder."""
    state = dict(before_state) if before_state is not None else capture_windows_settings_state()
    now = datetime.now()
    snap_id = f"snap_{int(time.time() * 1000)}"
    created_at = now.strftime("%Y-%m-%d %H:%M:%S")
    summary_list = list(changes_summary or [])

    record = {
        "snapshot_id": snap_id,
        "created_at": created_at,
        "label": label,
        "capsule_id": capsule_id,
        "before_state": state,
        "changes_summary": summary_list,
        "reverted": False,
    }

    store = _load_raw_store()
    store["snapshots"].insert(0, record)
    _save_raw_store(store)

    return BackupSnapshot(
        snapshot_id=snap_id,
        created_at=created_at,
        label=label,
        capsule_id=capsule_id,
        before_state=state,
        changes_summary=tuple(summary_list),
        reverted=False,
    )


def update_snapshot_changes(
    snapshot_id: str,
    changes_summary: List[str],
    extra_before_state: Optional[Dict[str, Any]] = None,
) -> None:
    store = _load_raw_store()
    for row in store.get("snapshots", []):
        if row.get("snapshot_id") == snapshot_id:
            row["changes_summary"] = list(changes_summary)
            if extra_before_state:
                before = dict(row.get("before_state", {}))
                before.update(extra_before_state)
                row["before_state"] = before
            break
    ok, err = _save_raw_store(store)
    if not ok:
        _log.warning("Snapshot özeti kaydedilemedi (%s): %s", snapshot_id, err)


def list_backup_snapshots() -> List[BackupSnapshot]:
    store = _load_raw_store()
    result: List[BackupSnapshot] = []
    for row in store.get("snapshots", []):
        try:
            result.append(
                BackupSnapshot(
                    snapshot_id=str(row.get("snapshot_id", "")),
                    created_at=str(row.get("created_at", "")),
                    label=str(row.get("label", "")),
                    capsule_id=str(row.get("capsule_id", "manual")),
                    before_state=dict(row.get("before_state", {})),
                    changes_summary=tuple(str(x) for x in row.get("changes_summary", [])),
                    reverted=bool(row.get("reverted", False)),
                )
            )
        except Exception:
            continue
    return result


def get_backup_snapshot(snapshot_id: str) -> Optional[BackupSnapshot]:
    """Belirtilen snapshot_id kaydını backups.json içinden döndürür."""
    sid = str(snapshot_id or "").strip()
    if not sid:
        return None
    for snap in list_backup_snapshots():
        if snap.snapshot_id == sid:
            return snap
    return None


def restore_backup_snapshot(snapshot_id: str) -> Tuple[bool, str]:
    """Kayıtlı bir snapshot'taki tüm Windows ayarlarını tek tıkla eski haline döndürür."""
    store = _load_raw_store()
    target_row: Optional[Dict[str, Any]] = None
    for row in store.get("snapshots", []):
        if row.get("snapshot_id") == snapshot_id:
            target_row = row
            break

    if target_row is None:
        return False, L("Yedek kaydı bulunamadı.", "Backup snapshot not found.")

    state = target_row.get("before_state", {})
    restored_parts: List[str] = []
    errors: List[str] = []

    power_guid = str(state.get("power_guid", "")).strip()
    if power_guid and sys.platform.startswith("win"):
        ok_p, err_p = set_active_power_scheme(power_guid)
        if ok_p:
            restored_parts.append(L("Güç Planı", "Power Plan"))
        else:
            errors.append(f"PowerPlan: {err_p}")

    if "game_mode" in state:
        ok_gm, err_gm = _write_hkcu_dword(r"Software\Microsoft\GameBar", "AutoGameModeEnabled", int(state["game_mode"]))
        if ok_gm:
            restored_parts.append(L("Oyun Modu", "Game Mode"))
        else:
            errors.append(err_gm)

    dvr_errs: List[str] = []
    if "game_dvr" in state:
        ok_d, err_d = _write_hkcu_dword(r"System\GameConfigStore", "GameDVR_Enabled", int(state["game_dvr"]))
        if not ok_d:
            dvr_errs.append(err_d)
    if "app_capture" in state:
        ok_c, err_c = _write_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
            "AppCaptureEnabled",
            int(state["app_capture"]),
        )
        if not ok_c:
            dvr_errs.append(err_c)
        elif not dvr_errs:
            restored_parts.append("Game DVR")
    errors.extend(dvr_errs)

    vis_errs: List[str] = []
    if "transparency" in state:
        ok_t, err_t = _write_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            "EnableTransparency",
            int(state["transparency"]),
        )
        if not ok_t:
            vis_errs.append(err_t)
    if "min_animate" in state:
        ok_m, err_m = _write_hkcu_str(
            r"Control Panel\Desktop\WindowMetrics",
            "MinAnimate",
            str(state["min_animate"]),
        )
        if not ok_m:
            vis_errs.append(err_m)
        elif not vis_errs:
            restored_parts.append(L("Görsel Efektler", "Visual Effects"))
    errors.extend(vis_errs)

    disabled_run = state.get("disabled_startup_run")
    if isinstance(disabled_run, dict) and disabled_run and winreg is not None:
        try:
            with winreg.CreateKey(winreg.HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Run") as rk:
                for r_name, r_val in disabled_run.items():
                    winreg.SetValueEx(rk, str(r_name), 0, winreg.REG_SZ, str(r_val))
            restored_parts.append(L(f"Başlangıç Uygulamaları ({len(disabled_run)})", f"Startup Apps ({len(disabled_run)})"))
        except OSError as exc:
            _log.error("Başlangıç kayıtları geri yüklenemedi: %s", exc)
            errors.append(f"StartupRun: {exc}")

    if "widgets_da" in state:
        ok_w, err_w = _write_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
            "TaskbarDa",
            int(state["widgets_da"]),
        )
        if ok_w:
            restored_parts.append("Widgets")
        else:
            errors.append(err_w)

    # Akıllı DNS değişikliği yedeği varsa önceki bağdaştırıcı DNS ayarlarını (Statik veya Otomatik/DHCP) geri yükle
    dns_backup = state.get("dns_backup")
    if isinstance(dns_backup, dict) and str(dns_backup.get("adapter_name", "")).strip():
        ad_name = str(dns_backup.get("adapter_name", "")).strip()
        was_dhcp = bool(dns_backup.get("is_dhcp", True))
        old_servers = [str(s).strip() for s in (dns_backup.get("servers") or []) if str(s).strip()]
        ok_dns, msg_dns = apply_windows_dns(
            adapter_name=ad_name,
            servers=None if (was_dhcp or not old_servers) else old_servers,
            set_auto=was_dhcp or (not old_servers),
        )
        if ok_dns:
            restored_parts.append(
                L(
                    f"DNS ({ad_name}: {'Otomatik/DHCP' if (was_dhcp or not old_servers) else ', '.join(old_servers)})",
                    f"DNS ({ad_name}: {'Auto/DHCP' if (was_dhcp or not old_servers) else ', '.join(old_servers)})",
                )
            )
        else:
            errors.append(msg_dns)
            if not restored_parts:
                return False, msg_dns

    # Kapsül veya Hızlı Bakım sırasında geri alınabilir kasaya taşınan önbellek dosyaları varsa birlikte geri yükle
    cleanup_batch_id = str(state.get("cleanup_batch_id", "")).strip()
    if cleanup_batch_id:
        cb_ok, cb_msg, cb_files, _ = restore_disk_cleanup_backup(cleanup_batch_id)
        if cb_ok and cb_files > 0:
            restored_parts.append(L(f"Önbellek Dosyaları ({cb_files:,})", f"Cache Files ({cb_files:,})"))
        elif not cb_ok and "bulunamadı" not in cb_msg.lower() and "not found" not in cb_msg.lower():
            errors.append(cb_msg)

    target_row["reverted"] = True
    saved_ok, saved_err = _save_raw_store(store)
    if not saved_ok:
        errors.append(L(f"Yedek kaydı güncellenemedi: {saved_err}", f"Failed to update backup log: {saved_err}"))

    if errors and not restored_parts:
        _log.error("Snapshot geri alma tamamen başarısız (%s): %s", snapshot_id, "; ".join(errors))
        return False, L(f"Geri alma hatası: {errors[0]}", f"Revert failed: {errors[0]}")

    summary = ", ".join(restored_parts) if restored_parts else L("Sistem ayarları", "System settings")
    warn_suffix = (
        L(f" (Uyarı: {errors[0]})", f" (Warning: {errors[0]})")
        if errors
        else ""
    )
    return True, L(
        f"Eski haline döndürüldü ({summary}) — {target_row.get('label', '')}{warn_suffix}",
        f"Reverted successfully ({summary}) — {target_row.get('label', '')}{warn_suffix}",
    )


def delete_backup_snapshot(snapshot_id: str) -> None:
    store = _load_raw_store()
    store["snapshots"] = [r for r in store.get("snapshots", []) if r.get("snapshot_id") != snapshot_id]
    _save_raw_store(store)


def log_recycled_files(
    file_paths: List[str],
    total_bytes: int,
    source_label: str = "",
) -> None:
    """Geri Dönüşüm Kutusuna taşınan dosyaları denetim günlüğüne kaydeder."""
    if not file_paths:
        return
    now = datetime.now()
    entry = {
        "entry_id": f"rec_{int(time.time() * 1000)}",
        "created_at": now.strftime("%Y-%m-%d %H:%M:%S"),
        "source_label": source_label or L("Artık Dosya Temizliği", "Residual File Cleanup"),
        "file_count": len(file_paths),
        "total_bytes": int(total_bytes),
        "sample_files": [Path(p).name for p in file_paths[:5]],
    }
    store = _load_raw_store()
    store["recycle_logs"].insert(0, entry)
    _save_raw_store(store)


def list_recycle_logs() -> List[RecycleLogEntry]:
    store = _load_raw_store()
    out: List[RecycleLogEntry] = []
    for row in store.get("recycle_logs", []):
        try:
            out.append(
                RecycleLogEntry(
                    entry_id=str(row.get("entry_id", "")),
                    created_at=str(row.get("created_at", "")),
                    source_label=str(row.get("source_label", "")),
                    file_count=int(row.get("file_count", 0)),
                    total_bytes=int(row.get("total_bytes", 0)),
                    sample_files=tuple(str(x) for x in row.get("sample_files", [])),
                )
            )
        except Exception:
            continue
    return out


def open_windows_recycle_bin() -> bool:
    if not sys.platform.startswith("win"):
        return False
    try:
        subprocess.Popen(["explorer.exe", "shell:RecycleBinFolder"])
        return True
    except Exception:
        return False


# ======================================================================
# C: Disk Temizleme 1-Tık Geri Alma Kasası (Reversible Cleanup Vault)
# ======================================================================
def clean_disk_items_reversible(
    items: List[DiskCleanupItem],
    label: str = "",
) -> Tuple[Optional[DiskCleanupBackup], int, int, int]:
    """Seçilen C: disk çerez, önbellek ve geçici dosyalarını geri alınabilir kasaya taşır.
    Aynı C: biriminde anlık taşıma yapar; tek tıkla orijinal konumuna geri yüklenebilir."""
    if not items:
        return None, 0, 0, 0

    now = datetime.now()
    batch_id = f"clean_{int(time.time() * 1000)}"
    created_at = now.strftime("%Y-%m-%d %H:%M:%S")
    batch_dir = _get_cleanup_vault_dir() / batch_id
    files_dir = batch_dir / "files"
    files_dir.mkdir(parents=True, exist_ok=True)

    entries: List[Dict[str, Any]] = []
    moved_files = 0
    freed_bytes = 0
    skipped_locked = 0
    touched_categories: List[str] = []
    counter = 0

    def _stage_file(fpath: Path) -> None:
        nonlocal moved_files, freed_bytes, skipped_locked, counter
        try:
            if not fpath.exists() or not fpath.is_file() or fpath.is_symlink():
                return
            sz = fpath.stat().st_size
            counter += 1
            safe_name = re.sub(r"[^A-Za-z0-9._-]", "_", fpath.name)[:80] or "file"
            rel_name = f"{counter:06d}_{safe_name}"
            dst = files_dir / rel_name
            shutil.move(str(fpath), str(dst))
            entries.append({"orig": str(fpath), "staged": rel_name, "size": int(sz)})
            moved_files += 1
            freed_bytes += sz
        except OSError:
            skipped_locked += 1

    for item in items:
        root = Path(item.path)
        before_cnt = moved_files

        if item.is_file_target:
            _stage_file(root)
            # Chromium Cookies-journal varsa birlikte yedekle
            journal = Path(str(root) + "-journal")
            if journal.exists() and journal.is_file():
                _stage_file(journal)
        elif root.exists() and root.is_dir():
            if item.glob_pattern:
                try:
                    for fpath in list(root.glob(item.glob_pattern)):
                        _stage_file(fpath)
                except OSError:
                    pass
            else:
                for dirpath, dirnames, filenames in os.walk(root, topdown=False):
                    for fname in filenames:
                        _stage_file(Path(dirpath) / fname)
                    for dname in dirnames:
                        dpath = Path(dirpath) / dname
                        try:
                            dpath.rmdir()
                        except OSError:
                            pass

        if moved_files > before_cnt and item.name not in touched_categories:
            touched_categories.append(item.name)

    if moved_files == 0:
        try:
            shutil.rmtree(batch_dir, ignore_errors=True)
        except Exception:
            pass
        return None, 0, 0, skipped_locked

    final_label = label or L(
        f"C: Disk Temizliği ({len(touched_categories)} kategori)",
        f"C: Disk Cleanup ({len(touched_categories)} categories)",
    )
    manifest = {
        "batch_id": batch_id,
        "created_at": created_at,
        "label": final_label,
        "categories": touched_categories,
        "file_count": moved_files,
        "total_bytes": freed_bytes,
        "skipped_locked": skipped_locked,
        "entries": entries,
    }
    manifest_path = batch_dir / "manifest.json"
    manifest_tmp = batch_dir / "manifest.json.tmp"
    try:
        with manifest_tmp.open("w", encoding="utf-8") as mf:
            json.dump(manifest, mf, ensure_ascii=False)
        os.replace(str(manifest_tmp), str(manifest_path))
    except Exception as exc:
        _log.error("Temizlik yedeği manifesti yazılamadı (%s): %s", manifest_path, exc)
        try:
            if manifest_tmp.exists():
                manifest_tmp.unlink()
        except OSError:
            pass

    record = {
        "batch_id": batch_id,
        "created_at": created_at,
        "label": final_label,
        "categories": touched_categories[:8],
        "file_count": moved_files,
        "total_bytes": int(freed_bytes),
        "skipped_locked": skipped_locked,
        "reverted": False,
        "purged": False,
    }
    store = _load_raw_store()
    store["cleanup_backups"].insert(0, record)
    ok_save, err_save = _save_raw_store(store)
    if not ok_save:
        _log.error("Temizlik yedeği backups.json'a kaydedilemedi (%s): %s", batch_id, err_save)

    return (
        DiskCleanupBackup(
            batch_id=batch_id,
            created_at=created_at,
            label=final_label,
            categories=tuple(touched_categories[:8]),
            file_count=moved_files,
            total_bytes=freed_bytes,
            skipped_locked=skipped_locked,
            reverted=False,
            purged=False,
        ),
        moved_files,
        freed_bytes,
        skipped_locked,
    )


def list_disk_cleanup_backups() -> List[DiskCleanupBackup]:
    store = _load_raw_store()
    out: List[DiskCleanupBackup] = []
    vault = _get_cleanup_vault_dir()
    for row in store.get("cleanup_backups", []):
        try:
            bid = str(row.get("batch_id", ""))
            reverted = bool(row.get("reverted", False))
            purged = bool(row.get("purged", False))
            if not reverted and not purged and not (vault / bid / "manifest.json").exists():
                purged = True
            out.append(
                DiskCleanupBackup(
                    batch_id=bid,
                    created_at=str(row.get("created_at", "")),
                    label=str(row.get("label", "")),
                    categories=tuple(str(x) for x in row.get("categories", [])),
                    file_count=int(row.get("file_count", 0)),
                    total_bytes=int(row.get("total_bytes", 0)),
                    skipped_locked=int(row.get("skipped_locked", 0)),
                    reverted=reverted,
                    purged=purged,
                )
            )
        except Exception:
            continue
    return out


def restore_disk_cleanup_backup(batch_id: str) -> Tuple[bool, str, int, int]:
    """Temizlenen çerez, önbellek ve geçici dosyaları orijinal C: konumlarına tek tıkla geri yükler."""
    batch_dir = _get_cleanup_vault_dir() / batch_id
    manifest_path = batch_dir / "manifest.json"
    files_dir = batch_dir / "files"

    if not manifest_path.exists():
        return (
            False,
            L("Bu temizlik yedeği bulunamadı veya kalıcı olarak boşaltılmış.", "Cleanup backup not found or already purged."),
            0,
            0,
        )

    try:
        with manifest_path.open("r", encoding="utf-8") as mf:
            manifest = json.load(mf)
    except Exception as exc:
        return False, L(f"Yedek manifesti okunamadı: {exc}", f"Failed to read backup manifest: {exc}"), 0, 0

    restored_files = 0
    restored_bytes = 0
    skipped = 0

    for entry in manifest.get("entries", []):
        orig_str = str(entry.get("orig", ""))
        staged_name = str(entry.get("staged", ""))
        if not orig_str or not staged_name:
            continue
        src = files_dir / staged_name
        dst = Path(orig_str)
        if not src.exists():
            continue
        try:
            dst.parent.mkdir(parents=True, exist_ok=True)
            if dst.exists():
                try:
                    dst.unlink()
                except OSError:
                    skipped += 1
                    continue
            shutil.move(str(src), str(dst))
            restored_files += 1
            restored_bytes += int(entry.get("size", 0))
        except OSError:
            skipped += 1

    if skipped == 0:
        shutil.rmtree(batch_dir, ignore_errors=True)

    store = _load_raw_store()
    for row in store.get("cleanup_backups", []):
        if row.get("batch_id") == batch_id:
            row["reverted"] = True
            break
    _save_raw_store(store)

    extra = (
        L(f" ({skipped} açık uygulama dosyası atlandı)", f" ({skipped} locked files skipped)")
        if skipped > 0
        else ""
    )
    msg = L(
        f"{restored_files:,} dosya ({format_bytes(restored_bytes)}) orijinal C: konumlarına geri yüklendi!{extra}",
        f"Restored {restored_files:,} files ({format_bytes(restored_bytes)}) back to their original C: locations!{extra}",
    )
    return restored_files > 0 or skipped == 0, msg, restored_files, restored_bytes


def purge_disk_cleanup_backup(batch_id: str) -> Tuple[bool, str]:
    """Geri alma kasasındaki yedeği kalıcı olarak silerek disk alanını tamamen serbest bırakır."""
    batch_dir = _get_cleanup_vault_dir() / batch_id
    purge_err = ""
    try:
        if batch_dir.exists():
            shutil.rmtree(batch_dir)
    except Exception as exc:
        purge_err = str(exc)
        _log.warning("Yedek klasörü tam temizlenemedi (%s): %s", batch_dir, exc)

    store = _load_raw_store()
    store["cleanup_backups"] = [r for r in store.get("cleanup_backups", []) if r.get("batch_id") != batch_id]
    ok_save, err_save = _save_raw_store(store)
    if not ok_save:
        return False, L(f"Yedek kaydı güncellenemedi: {err_save}", f"Failed to update backup store: {err_save}")
    if purge_err:
        return True, L(
            f"Temizlik yedeği listeden kaldırıldı (kısmi klasör uyarısı: {purge_err}).",
            f"Cleanup backup removed (partial folder warning: {purge_err}).",
        )
    return True, L("Temizlik yedeği kalıcı olarak boşaltıldı ve disk alanı serbest bırakıldı.", "Cleanup backup permanently purged and space reclaimed.")
