from __future__ import annotations

import ctypes
import json
import mimetypes
import os
import secrets
import shutil
import subprocess
import sys
import threading
import time
import urllib.parse
import webbrowser
from dataclasses import asdict
from datetime import datetime
from http import HTTPStatus
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import Any, Callable, Dict, List, Optional, Tuple

import psutil

try:
    import pystray
    from PIL import Image, ImageDraw
except Exception:
    pystray = None  # type: ignore[assignment]
    Image = None  # type: ignore[assignment]
    ImageDraw = None  # type: ignore[assignment]

from ai_optimizer import (
    AIAnalysisSnapshot,
    PROFILE_BALANCED,
    PROFILE_GAMING,
    PROFILE_QUIET,
    analyze_ai_optimizations,
    apply_ai_optimization,
    apply_smart_dns_provider,
    flush_dns_cache,
    get_smart_dns_status,
    normalize_profile_key,
    preview_optimization_changes,
    revert_smart_dns,
    run_smart_dns_benchmark,
)
from backup_manager import (
    clean_disk_items_reversible,
    create_backup_snapshot,
    delete_backup_snapshot,
    list_backup_snapshots,
    list_disk_cleanup_backups,
    list_recycle_logs,
    log_recycled_files,
    open_windows_recycle_bin,
    purge_disk_cleanup_backup,
    restore_backup_snapshot,
    restore_disk_cleanup_backup,
    update_snapshot_changes,
)
from capsules import (
    AutoCapsuleWatcher,
    CAPSULE_BALANCED,
    CAPSULE_CUSTOM,
    CAPSULE_EDITING,
    CAPSULE_GAMING,
    CAPSULE_WORKSTATION,
    analyze_duplicate_safety,
    build_quick_health_categories,
    compute_capsule_delta,
    describe_finding_auto_fix,
    discover_user_apps,
    execute_finding_auto_fix,
    get_capsule_specs,
    preview_capsule_changes,
    run_capsule,
    run_quick_health_fix,
)
from i18n import L, LANG_EN, LANG_TR, get_lang, set_lang
from scanner import (
    DiagnosticFinding,
    DiskCleanupItem,
    DriverScanReport,
    ScanResult,
    SystemIntegrityReport,
    SystemSpecs,
    analyze_downloads_lifecycle,
    format_bytes,
    get_available_drives,
    get_live_system_metrics,
    get_official_driver_url,
    get_system_specs,
    get_top_ram_processes,
    get_villain_radar,
    hidden_startupinfo,
    launch_elevated_sfc_verify,
    resolve_official_driver_source,
    run_driver_scan,
    run_real_system_scan,
    run_windows_integrity_scan,
    scan_c_drive_cleanup_items,
    scan_dev_disk_inventory,
    send_to_recycle_bin,
    summarize_integrity_report,
)
from sensors import (
    apply_windows_cooling_policy,
    read_thermal_snapshot,
)

_FAN_CURVE_PROFILES: Dict[str, List[List[float]]] = {
    "Sessiz": [[30, 18], [50, 28], [65, 45], [80, 72], [90, 92]],
    "Otomatik": [[30, 25], [48, 38], [62, 58], [75, 80], [88, 100]],
    "Performans": [[30, 38], [45, 52], [60, 72], [72, 90], [84, 100]],
    "Turbo": [[30, 58], [45, 74], [60, 90], [72, 100], [85, 100]],
}
from settings_store import load_settings, save_settings
from win_system_helpers import get_logger, write_hkcu_dword, write_hkcu_str

_APP_LOG = get_logger("web_app")


def _resource_path(rel_path: str) -> Path:
    base = Path(getattr(sys, "_MEIPASS", Path(__file__).resolve().parent))
    return base / rel_path


class CoreOptimizerState:
    """Thread-safe canlı sistem tarama, önbellek ve oturum durumu."""

    def __init__(self) -> None:
        self.lock = threading.RLock()
        saved = load_settings()
        set_lang(str(saved.get("language", LANG_TR)))
        self.active_capsule_id: str = str(saved.get("active_capsule", ""))
        self.custom_apps: List[str] = [str(x) for x in saved.get("custom_capsule_apps", []) if str(x).strip()]
        self.ai_profile: str = normalize_profile_key(str(saved.get("ai_profile", PROFILE_GAMING)))
        self.fan_profile: str = str(saved.get("fan_profile", "Otomatik"))
        self.guard_enabled: bool = bool(saved.get("anomaly_guard_enabled", True))

        self.system_specs: Optional[SystemSpecs] = None
        self.scan_result: Optional[ScanResult] = None
        self.is_scanning: bool = False
        self.scan_pct: int = 0
        self.scan_msg: str = ""
        self.scan_path: str = ""
        self.scan_status: str = ""

        self.c_cleanup_items: List[DiskCleanupItem] = []
        self.is_cleanup_scanning: bool = False
        self.dismissed_dup_ids: set[str] = set()
        self.recycled_download_ids: set[str] = set()
        # Önceki oturumlarda uygulanan tüm düzeltme ve hedefleri diskten geri yükle (kapanıp açılınca sıfırlanmasın!)
        self.applied_finding_ids: set[str] = {
            str(x) for x in saved.get("applied_finding_ids", []) if str(x).strip()
        }
        self.completed_goal_ids: set[str] = {
            str(x) for x in saved.get("completed_goal_ids", []) if str(x).strip()
        }
        self.applied_opt_ids: set[str] = {
            str(x) for x in saved.get("applied_opt_ids", []) if str(x).strip()
        }

        self.integrity_report: Optional[SystemIntegrityReport] = None
        self.driver_report: Optional[DriverScanReport] = None
        self.ai_snapshot: Optional[AIAnalysisSnapshot] = None

        self.anomalies: List[Dict[str, Any]] = []
        self.tray_notifier: Optional[Callable[[str, str], None]] = None
        self.watchdog: Optional["SystemAnomalyWatchdog"] = None
        self.tray_controller: Optional["TrayController"] = None
        self.auto_capsule_watcher: Optional[AutoCapsuleWatcher] = AutoCapsuleWatcher(
            get_scan_result=lambda: self.scan_result,
            get_custom_apps=lambda: list(self.custom_apps),
            on_event=self._on_auto_capsule_event,
            on_capsule_state_change=self._on_auto_capsule_state_change,
        )

        self.last_heartbeat: float = time.monotonic()
        self.shutdown_requested: bool = False

        # Arka planda donanım bilgilerini anında yükle
        threading.Thread(target=self._load_specs_bg, daemon=True).start()

    def _on_auto_capsule_state_change(self, capsule_id: str) -> None:
        with self.lock:
            self.active_capsule_id = capsule_id
        self.persist_fixes_state()

    def _on_auto_capsule_event(self, ev: Dict[str, Any]) -> None:
        etype = str(ev.get("event_type", ""))
        cid = str(ev.get("capsule_id", ""))
        trig = str(ev.get("trigger_app", ""))
        title = str(ev.get("title", "Core Optimizer"))
        msg = str(ev.get("message", ""))
        if etype == "capsule_suggested":
            self.push_anomaly(
                kind="auto_capsule_suggest",
                severity="warn",
                title=title,
                message=msg,
                metric_badge=trig or cid.upper(),
                action_hint=f"run_capsule:{cid}",
                notify_os=True,
            )
        elif etype == "auto_triggered":
            self.push_anomaly(
                kind="auto_capsule_triggered",
                severity="warn",
                title=title,
                message=msg,
                metric_badge=f"OTO • {trig}" if trig else "OTO",
                action_hint="nav:backups",
                notify_os=True,
            )
        elif etype == "auto_reverted":
            self.push_anomaly(
                kind="auto_capsule_reverted",
                severity="warn",
                title=title,
                message=msg,
                metric_badge="GERİ ALINDI ✓",
                action_hint="nav:backups",
                notify_os=True,
            )
        elif etype == "suggestion_expired":
            self.clear_capsule_suggestions(trig)

    def clear_capsule_suggestions(self, trigger_app: str = "") -> None:
        """Tetikleyen oyun/uygulama kapandığında eski öneri uyarılarını ve açık tepsi bildirimlerini temizler."""
        target = (trigger_app or "").strip().lower()
        with self.lock:
            if target:
                self.anomalies = [
                    a
                    for a in self.anomalies
                    if not (
                        a.get("kind") == "auto_capsule_suggest"
                        and str(a.get("metric_badge", "")).strip().lower() == target
                    )
                ]
            else:
                self.anomalies = [a for a in self.anomalies if a.get("kind") != "auto_capsule_suggest"]
            tray = self.tray_controller
        if tray is not None:
            try:
                tray.dismiss_toast_tag(target or "auto_capsule_suggest")
            except Exception:
                pass

    def run_capsule_from_tray(self, capsule_id: str, trigger_app: str = "", alert_id: str = "") -> None:
        """Sağ alt Windows tepsi bildirimindeki 'Kapsülü Başlat' butonundan kapsülü arka planda başlatır."""
        if alert_id:
            self.dismiss_anomaly(alert_id)
        if trigger_app:
            self.clear_capsule_suggestions(trigger_app)

        def _worker() -> None:
            try:
                res = run_capsule(
                    capsule_id,
                    self.scan_result,
                    self.custom_apps,
                    trigger_app=trigger_app or "",
                )
                with self.lock:
                    self.active_capsule_id = capsule_id
                if self.auto_capsule_watcher is not None:
                    self.auto_capsule_watcher.notify_manual_override(capsule_id)
                self.persist_fixes_state()
                tray = self.tray_controller
                if tray is not None:
                    tray.notify(
                        L("Kapsül Aktif ✓", "Capsule Active ✓"),
                        res.summary
                        or L(
                            "Seçilen kapsül otomatik yedekle uygulandı.",
                            "Selected capsule applied with automatic backup.",
                        ),
                        severity="info",
                        metric_badge=trigger_app or capsule_id.upper(),
                        action_hint="open_app",
                        duration_ms=7000,
                    )
            except Exception as exc:
                _APP_LOG.warning("Tepsi bildiriminden kapsül başlatılamadı (%s): %s", capsule_id, exc)

        threading.Thread(target=_worker, name="TrayCapsuleRunner", daemon=True).start()

    def serialize_auto_capsule(self) -> Dict[str, Any]:
        if self.auto_capsule_watcher is None:
            return {
                "enabled": False,
                "mode": "suggest",
                "revert_enabled": True,
                "cooldown_sec": 60,
                "revert_delay_sec": 12,
                "active_snapshot_id": "",
                "trigger_app": "",
                "triggered_capsule_id": "",
                "manual_override": False,
                "last_event": None,
            }
        return self.auto_capsule_watcher.get_status()

    def push_anomaly(
        self,
        kind: str,
        severity: str,
        title: str,
        message: str,
        metric_badge: str = "",
        action_hint: str = "open_health_modal",
        notify_os: bool = True,
    ) -> Dict[str, Any]:
        alert = {
            "alert_id": f"al_{int(time.time() * 1000)}_{secrets.token_hex(3)}",
            "timestamp": datetime.now().strftime("%H:%M:%S"),
            "created_ts": time.time(),
            "kind": kind,
            "severity": severity,
            "title": title,
            "message": message,
            "metric_badge": metric_badge,
            "action_hint": action_hint,
            "os_notified": False,
        }
        with self.lock:
            self.anomalies.insert(0, alert)
            if len(self.anomalies) > 20:
                self.anomalies = self.anomalies[:20]
            tray = self.tray_controller
            notifier = self.tray_notifier
        if notify_os:
            delivered = False
            if tray is not None:
                try:
                    delivered = bool(tray.notify_alert(alert))
                except Exception:
                    delivered = False
            elif notifier is not None:
                try:
                    notifier(title, message)
                    delivered = True
                except Exception:
                    delivered = False
            alert["os_notified"] = delivered
        return alert

    def serialize_anomalies(self) -> List[Dict[str, Any]]:
        with self.lock:
            return list(self.anomalies[:10])

    def dismiss_anomaly(self, alert_id: str = "") -> None:
        with self.lock:
            if not alert_id:
                self.anomalies.clear()
            else:
                self.anomalies = [a for a in self.anomalies if a.get("alert_id") != alert_id]

    def _load_specs_bg(self) -> None:
        try:
            specs = get_system_specs()
            with self.lock:
                self.system_specs = specs
        except Exception:
            pass

    def touch(self) -> None:
        self.last_heartbeat = time.monotonic()

    def persist_fixes_state(self) -> None:
        """Uygulanan tüm düzeltmeleri, hedefleri ve aktif kapsülü kalıcı settings.json dosyasına kaydeder."""
        with self.lock:
            payload = {
                "applied_finding_ids": sorted(self.applied_finding_ids),
                "completed_goal_ids": sorted(self.completed_goal_ids),
                "applied_opt_ids": sorted(self.applied_opt_ids),
                "active_capsule": self.active_capsule_id,
                "fan_profile": self.fan_profile,
                "ai_profile": self.ai_profile,
                "anomaly_guard_enabled": self.guard_enabled,
            }
        save_settings(payload)

    def start_scan(self) -> bool:
        with self.lock:
            if self.is_scanning:
                return False
            self.is_scanning = True
            self.scan_pct = 4
            self.scan_msg = L("Akıllı sistem taraması başlatılıyor...", "Starting smart system scan...")
            self.scan_path = "C:\\"
            self.scan_status = L("Taranıyor...", "Scanning...")
            self.dismissed_dup_ids.clear()
            self.recycled_download_ids.clear()
            # NOT: self.applied_finding_ids ve self.completed_goal_ids korunur; düzeltmeler sıfırlanmaz!

        def _worker() -> None:
            def _on_prog(pct: int, msg: str, status: str) -> None:
                title, path = (msg.split("||", 1) if "||" in msg else (msg, ""))
                with self.lock:
                    self.scan_pct = max(0, min(99, int(pct)))
                    self.scan_msg = title.strip()
                    self.scan_path = path.strip()
                    self.scan_status = status

            try:
                res = run_real_system_scan(progress_cb=_on_prog)
                c_items = scan_c_drive_cleanup_items()
                with self.lock:
                    self.scan_result = res
                    self.c_cleanup_items = c_items
                    self.scan_pct = 100
                    self.scan_msg = L("Gerçek sistem taraması tamamlandı.", "Real-time system scan complete.")
                    self.scan_status = L("Tamamlandı", "Completed")
                    self.is_scanning = False
            except Exception as exc:
                with self.lock:
                    self.scan_msg = f"Error: {exc}"
                    self.is_scanning = False

        threading.Thread(target=_worker, daemon=True).start()
        return True

    def serialize_scan(self) -> Optional[Dict[str, Any]]:
        with self.lock:
            res = self.scan_result
            if res is None:
                return None

            sys_drv = os.environ.get("SystemDrive", "C:").upper().rstrip("\\")
            dup_groups = []
            for g in res.duplicate_groups:
                if getattr(g, "drive", sys_drv).upper().rstrip("\\") != sys_drv:
                    continue
                rem_copies = [c for c in g.copies if c.item_id not in self.dismissed_dup_ids]
                if not rem_copies:
                    continue
                advice = analyze_duplicate_safety(g)
                dup_groups.append(
                    {
                        "group_id": g.group_id,
                        "title": g.title,
                        "match_percent": g.match_percent,
                        "original_path": g.original_path,
                        "drive": sys_drv,
                        "total_bytes": sum(c.size_bytes for c in rem_copies),
                        "total_human": format_bytes(sum(c.size_bytes for c in rem_copies)),
                        "advice": asdict(advice),
                        "copies": [
                            {
                                "item_id": c.item_id,
                                "path": c.path,
                                "size_bytes": c.size_bytes,
                                "size_human": format_bytes(c.size_bytes),
                            }
                            for c in rem_copies
                        ],
                    }
                )

            qh_cats = []
            for c in build_quick_health_categories(res):
                row = asdict(c)
                if c.cat_id in self.completed_goal_ids:
                    row["severity"] = "clean"
                    row["status_text"] = L("Tamamlandı ✓", "Completed ✓")
                    row["completed"] = True
                else:
                    row["completed"] = (c.severity == "clean")
                qh_cats.append(row)

            findings = [
                {
                    "rec_id": f.rec_id,
                    "category": f.category,
                    "title": f.title,
                    "impact": f.impact,
                    "description": f.description,
                    "action_type": f.action_type,
                    "target_path": f.target_path or "",
                    "applied": f.rec_id in self.applied_finding_ids,
                }
                for f in res.findings
            ]

            # Önceden uygulanan bulgular & tamamlanan hedefler için sağlık skorunu kalıcı olarak koru
            score_bonus = 0
            for f in res.findings:
                if f.rec_id in self.applied_finding_ids:
                    imp = (f.impact or "").lower()
                    if "yüksek" in imp or "high" in imp:
                        score_bonus += 8
                    elif "orta" in imp or "medium" in imp:
                        score_bonus += 5
                    else:
                        score_bonus += 3
            if self.completed_goal_ids:
                score_bonus += min(15, len(self.completed_goal_ids) * 3)
            adjusted_health_score = min(100, int(res.health_score) + score_bonus)

            dl_items = [
                asdict(it)
                for it in getattr(res, "downloads_lifecycle", ())
                if it.item_id not in self.recycled_download_ids and os.path.exists(it.path)
            ]
            return {
                "health_score": adjusted_health_score,
                "total_junk_bytes": res.total_junk_bytes,
                "total_junk_human": format_bytes(res.total_junk_bytes),
                "total_junk_files": res.total_junk_files,
                "total_duplicate_bytes": sum(g["total_bytes"] for g in dup_groups),
                "total_duplicate_human": format_bytes(sum(g["total_bytes"] for g in dup_groups)),
                "total_duplicate_files": sum(len(g["copies"]) for g in dup_groups),
                "large_downloads_bytes": res.large_downloads_bytes,
                "large_downloads_human": format_bytes(res.large_downloads_bytes),
                "large_downloads_count": res.large_downloads_count,
                "downloads_lifecycle": dl_items,
                "downloads_recommended_count": sum(1 for it in dl_items if it.get("default_selected")),
                "downloads_protected_count": sum(1 for it in dl_items if it.get("protected")),
                "startup_count": len(res.startup_items),
                "startup_items": list(res.startup_items[:12]),
                "running_services_count": res.running_services_count,
                "defender_enabled": res.defender_enabled,
                "findings": findings,
                "duplicate_groups": dup_groups,
                "quick_health": qh_cats,
                "top_ram_processes": [{"name": n, "mb": round(mb, 1)} for n, mb in res.top_ram_processes],
                "metrics": [asdict(m) for m in res.metrics],
            }

    def serialize_cleanup_items(self) -> List[Dict[str, Any]]:
        with self.lock:
            items = list(self.c_cleanup_items)
        return [
            {
                "item_id": it.item_id,
                "category": it.category,
                "name": it.name,
                "description": it.description,
                "path": it.path,
                "total_bytes": it.total_bytes,
                "size_human": format_bytes(it.total_bytes),
                "file_count": it.file_count,
                "is_cookie": it.is_cookie,
                "default_selected": it.default_selected,
            }
            for it in items
        ]

    def serialize_backups(self) -> Dict[str, Any]:
        snaps = [asdict(s) for s in list_backup_snapshots()]
        c_bks = []
        for b in list_disk_cleanup_backups():
            d = asdict(b)
            d["size_human"] = format_bytes(b.total_bytes)
            c_bks.append(d)
        r_logs = []
        for r in list_recycle_logs():
            d = asdict(r)
            d["size_human"] = format_bytes(r.total_bytes)
            r_logs.append(d)
        return {
            "snapshots": snaps,
            "cleanup_backups": c_bks,
            "recycle_logs": r_logs,
        }


def _process_ai_chat(state: CoreOptimizerState, raw_text: str) -> Dict[str, Any]:
    low = raw_text.strip().lower()
    scan = state.scan_result
    specs = state.system_specs
    metrics = get_live_system_metrics(non_blocking=True)
    m_map = {m.key: m for m in metrics}
    top_ram = get_top_ram_processes(limit=5)
    drives = get_available_drives()
    c_drv = next((d for d in drives if d.letter == "C:"), drives[0] if drives else None)

    cpu_val = m_map["CPU"].value if "CPU" in m_map else "—"
    ram_val = m_map["RAM"].value if "RAM" in m_map else "—"
    ram_ratio = int(round((m_map["RAM"].ratio if "RAM" in m_map else 0.0) * 100))
    c_free_str = f"{c_drv.free_gb:.1f} GB / {c_drv.total_gb:.0f} GB" if c_drv else "—"

    # 1) Sıcaklık, Fan, GPU / CPU / Anakart Analizi
    if low.startswith("/fan") or any(
        k in low for k in ("ısın", "isin", "sıcak", "sicak", "derece", "fan", "termal", "ses çıkar", "gürültü", "thermal", "temp", "hot", "cool", "anakart", "motherboard")
    ):
        th = read_thermal_snapshot(check_wmi=True)
        gpu_txt = f"{th.gpu_temp_c:.0f} °C ({th.gpu_name}" + (f", {th.gpu_power_w:.0f}W" if th.gpu_power_w is not None else "") + (f", Fan %{th.gpu_fan_pct}" if th.gpu_fan_pct is not None else "") + ")" if th.gpu_temp_c is not None else "—"
        cpu_txt = f"{th.cpu_temp_c:.0f} °C ({th.cpu_source}" + (f", {th.cpu_fan_rpm} RPM" if th.cpu_fan_rpm else "") + ")"
        mobo_txt = f"{th.mobo_temp_c:.0f} °C ({th.mobo_source}" + (f", Kasa {th.case_fan_rpm} RPM" if th.case_fan_rpm else "") + ")"

        max_t = max(th.cpu_temp_c, th.mobo_temp_c, th.gpu_temp_c or 0.0)
        if max_t >= 78:
            verdict = L(
                "🔥 Sistem şu an yüksek sıcaklıkta çalışıyor! 'Turbo' veya 'Performans' fan eğrisine geçmeni ve arka plan yükünü hafifletmeni öneririm.",
                "🔥 Your PC is running hot right now! I recommend switching to 'Turbo' or 'Performans' cooling and trimming background load.",
            )
            rec_prof = "Turbo"
        elif max_t >= 62:
            verdict = L(
                "⚠ Sıcaklıklar orta-yüksek seviyede. Oyun veya render sırasında 'Performans' profili termal darboğazı önler.",
                "⚠ Temperatures are moderately warm. 'Performans' cooling profile will prevent thermal throttling during heavy loads.",
            )
            rec_prof = "Performans"
        else:
            verdict = L(
                "✓ Tüm sensörler serin ve ideal aralıkta! Daha sessiz çalışma için 'Sessiz' veya dengeli kullanım için 'Otomatik' profilde kalabilirsin.",
                "✓ All sensors look cool and healthy! You can stay on 'Otomatik' or switch to 'Sessiz' for quieter acoustics.",
            )
            rec_prof = "Sessiz"

        return {
            "reply": L(
                f"🌡 Canlı Termal Analiz (Aktif Profil: {state.fan_profile}):\n"
                f"• İşlemci (CPU): {cpu_txt}\n"
                f"• Ekran Kartı (GPU): {gpu_txt}\n"
                f"• Anakart: {mobo_txt}\n\n"
                f"{verdict}",
                f"🌡 Live Thermal Analysis (Active Profile: {state.fan_profile}):\n"
                f"• Processor (CPU): {cpu_txt}\n"
                f"• Graphics (GPU): {gpu_txt}\n"
                f"• Motherboard: {mobo_txt}\n\n"
                f"{verdict}",
            ),
            "actions": [
                {"label": L(f"❄ {rec_prof} Fan Profilini Uygula", f"❄ Apply {rec_prof} Fan Profile"), "action": "set_fan_profile", "payload": rec_prof},
                {"label": L("◐ Isı & Fan Eğrisini Aç", "◐ Open Thermal & Fan Curves"), "action": "open_tool", "payload": "thermal"},
            ],
        }

    # 2) RAM / Bellek Tüketimi Analizi
    if any(k in low for k in ("ram", "bellek", "memory", "tüketiyor", "tuketiyor")):
        top_lines = "\n".join(f"  {i}. {name} — {mb:.0f} MB" for i, (name, mb) in enumerate(top_ram, start=1))
        has_wv = any("webview" in n.lower() for n, _ in top_ram)
        has_chrome = any("chrome" in n.lower() for n, _ in top_ram)
        tips = []
        if has_wv:
            tips.append(L("• Arka planda `msedgewebview2.exe` yüksek bellek tutuyor — WebView2 & Widgets hafifletmesiyle anında RAM boşaltabilirsin.", "• `msedgewebview2.exe` is holding background RAM — trimming WebView2 & Widgets will reclaim memory immediately."))
        if has_chrome:
            tips.append(L("• Chrome şu an en büyük bellek tüketicilerinden biri; kullanmadığın sekmeleri uyku moduna almak ve Chrome önbelleğini temizlemek belirgin rahatlama sağlar.", "• Chrome is a top memory consumer; sleeping idle tabs and clearing Chrome cache will noticeably free RAM."))
        if ram_ratio >= 75:
            tips.append(L("• Bellek yükün %75 üzerinde — tek tıkla Win32 RAM sıkıştırma ve arka plan optimizasyonu öneriyorum.", "• Memory load is above 75% — I recommend running 1-click Win32 RAM trimming now."))
        if not tips:
            tips.append(L("• Bellek dağılımın dengeli; yine de tek tıkla arka plan bellek sıkıştırma uygulayarak ekstra alan açabilirsin.", "• Memory distribution looks healthy; you can still run a quick background RAM trim anytime."))

        return {
            "reply": L(
                f"◈ Canlı RAM Analizi (Kullanım: {ram_val}):\n{top_lines}\n\n"
                f"✦ Sana Özel Önerilerim:\n" + "\n".join(tips),
                f"◈ Live RAM Breakdown (Usage: {ram_val}):\n{top_lines}\n\n"
                f"✦ Specific Recommendations:\n" + "\n".join(tips),
            ),
            "actions": [
                {"label": L("⚡ RAM & Arka Planı Şimdi Rahatlat", "⚡ Trim Background RAM Now"), "action": "apply_finding", "payload": "find_ram_high"},
                {"label": L("✦ AI Sağlık Çözüm Planı", "✦ AI Health Fix Plan"), "action": "open_health_modal", "payload": ""},
            ],
        }

    # 3) Başlangıç / Açılış Hızlandırma Analizi
    if any(k in low for k in ("başlangıç", "baslangic", "açılış", "acilis", "startup", "boot")):
        st_items = list(scan.startup_items) if scan else []
        st_cnt = len(st_items)
        st_preview = ", ".join(st_items[:6]) + (f" (+{st_cnt - 6})" if st_cnt > 6 else "") if st_items else L("Tarama verisi bekleniyor", "Waiting for scan")
        advice = (
            L(
                f"Windows açılışında {st_cnt} uygulama otomatik başlıyor — ideal sayı 6 ve altıdır. "
                "Defender, ses ve ekran kartı sürücülerini koruyarak gereksiz başlangıç kayıtlarını otomatik kapatıp snapshot yedeğine alabilirim.",
                f"{st_cnt} apps launch automatically at Windows boot — ideally keep this at 6 or fewer. "
                "I can safely disable non-essential startup entries while protecting Defender & drivers, backed up to a 1-click snapshot.",
            )
            if st_cnt >= 7
            else L(
                f"Başlangıç listen gayet sade ({st_cnt} öğe). Açılış süren iyi durumda.",
                f"Your startup list is already tidy ({st_cnt} items). Boot performance looks good.",
            )
        )
        return {
            "reply": L(
                f"🚀 Başlangıç Uygulamaları Analizi ({st_cnt} Öğe):\n• Tespit edilenler: {st_preview}\n\n{advice}",
                f"🚀 Startup Apps Analysis ({st_cnt} Items):\n• Detected: {st_preview}\n\n{advice}",
            ),
            "actions": [
                {"label": L("🚀 Başlangıç Uygulamalarını Otomatik Optimize Et", "🚀 Auto-Optimize Startup Apps"), "action": "apply_finding", "payload": "find_startup"},
            ],
        }

    # 4) C: Disk / Yer Açma / Çerez & Önbellek Analizi
    if low.startswith(("/temizle", "/cleanup", "/disk", "/artik", "/cerez")) or any(
        k in low for k in ("temizle", "çerez", "cerez", "cookie", "önbellek", "onbellek", "disk", "yer aç", "yer ac", "artık", "kopya", "clean", "cache", "space", "storage")
    ):
        c_items = state.c_cleanup_items or scan_c_drive_cleanup_items()
        with state.lock:
            state.c_cleanup_items = c_items
        total_c_b = sum(it.total_bytes for it in c_items)
        top_cats = sorted(c_items, key=lambda x: x.total_bytes, reverse=True)[:4]
        cat_lines = "\n".join(
            f"  • {it.name}: {format_bytes(it.total_bytes)} ({it.file_count:,} {L('dosya', 'files')})"
            for it in top_cats
        ) or L("  • C: önbellekleri şu an oldukça temiz.", "  • C: caches are currently very clean.")
        dl_line = (
            L(
                f"\n• İndirilenler'de 50 MB+ {scan.large_downloads_count} büyük kurulum/arşiv ({format_bytes(scan.large_downloads_bytes)}) mevcut.",
                f"\n• Found {scan.large_downloads_count} large installers/archives ({format_bytes(scan.large_downloads_bytes)}) in Downloads.",
            )
            if scan and scan.large_downloads_count > 0
            else ""
        )
        return {
            "reply": L(
                f"◫ C: Disk Alanı & Temizlik Raporu (Boş: {c_free_str}):\n"
                f"En çok yer kaplayan güvenli C: önbellek/çerez alanların (Toplam {format_bytes(total_c_b)}):\n{cat_lines}{dl_line}\n\n"
                "🛡 Belgelerim klasörüne asla dokunulmaz; temizlenen her şey 1-Tık Geri Al kasasına yedeklenir.",
                f"◫ C: Drive Space & Cleanup Report (Free: {c_free_str}):\n"
                f"Largest cleanable C: cache/cookie targets (Total {format_bytes(total_c_b)}):\n{cat_lines}{dl_line}\n\n"
                "🛡 Documents folder is strictly protected; every cleaned item stays 1-Click Undoable.",
            ),
            "actions": [
                {"label": L("◫ C: Disk Temizlemeyi Aç", "◫ Open C: Disk Cleanup"), "action": "nav", "payload": "cleanup"},
                {"label": L("⚡ Büyük İndirmeleri Temizle", "⚡ Clean Large Downloads"), "action": "apply_finding", "payload": "find_large_dl"},
            ],
        }

    # 5) Gaming / FPS Optimizasyonu
    if low.startswith("/gaming") or any(k in low for k in ("gaming", "oyun", "fps", "valorant", "cs2", "gta", "drop", "stutter")):
        th = read_thermal_snapshot(check_wmi=False)
        gpu_info = f"{th.gpu_name}" + (f" ({th.gpu_temp_c:.0f} °C)" if th.gpu_temp_c is not None else "")
        top1 = f"{top_ram[0][0]} ({top_ram[0][1]:.0f} MB)" if top_ram else "—"
        return {
            "reply": L(
                f"🎮 Sistemine Özel FPS & Oyun Optimizasyon Planı:\n"
                f"• Ekran Kartı: {gpu_info} | Canlı RAM: {ram_val} | En yoğun süreç: {top1}\n\n"
                "1. Gaming Kapsülü ile Yüksek Performans güç planı + Windows Oyun Modu + Xbox Game DVR kapatma uygula (anlık takılmaları / micro-stutter'ı azaltır).\n"
                "2. Oyun öncesi arka plandaki WebView2 / OEM yardımcılarının RAM belleğini sıkıştır.\n"
                "3. GPU 70 °C üstüne çıkıyorsa 'Performans' soğutma profiline geç.\n\n"
                "Tüm değişiklikler öncesi otomatik snapshot alınır — tek tıkla geri dönebilirsin.",
                f"🎮 Personalized FPS & Gaming Optimization Plan:\n"
                f"• GPU: {gpu_info} | Live RAM: {ram_val} | Top process: {top1}\n\n"
                "1. Launch the Gaming Capsule for High Performance power plan + Game Mode + disabling Xbox Game DVR (cuts micro-stutter).\n"
                "2. Trim background WebView2 / OEM helper RAM before gaming.\n"
                "3. Switch to 'Performans' cooling if GPU exceeds 70 °C.\n\n"
                "An automatic snapshot is taken first — 100% reversible.",
            ),
            "actions": [
                {"label": L("🎮 Gaming Kapsülünü Başlat", "🎮 Launch Gaming Capsule"), "action": "run_capsule", "payload": CAPSULE_GAMING},
                {"label": L("⚡ WebView & RAM Hafiflet", "⚡ Trim WebView & RAM"), "action": "apply_finding", "payload": "villain_webview_cluster"},
            ],
        }

    # 5b) Dengeli / Günlük Kullanım (Tarayıcı, Film/Dizi, Sosyal Medya)
    if low.startswith(("/dengeli", "/gunluk", "/daily", "/balanced")) or any(
        k in low for k in ("dengeli", "günlük", "gunluk", "film", "dizi", "sosyal medya", "tarayıcı", "youtube", "netflix", "daily", "balanced", "stream")
    ):
        return {
            "reply": L(
                f"🌿 Dengeli / Günlük Kullanım Kapsülü (Anlık: CPU {cpu_val} • RAM {ram_val}):\n"
                "1. Windows Güç Planı Dengeli moda alınır, soğutma profili sessiz/serin günlük kullanıma geçer.\n"
                "2. Arka plan Xbox Game DVR kapatılarak tarayıcı, YouTube/Netflix film izleme ve sosyal medyada takılmalar önlenir.\n"
                "3. DNS önbelleği yenilenip geçici dosyalar güvenle temizlenir (%100 geri alınabilir).",
                f"🌿 Balanced / Daily Use Capsule (Live: CPU {cpu_val} • RAM {ram_val}):\n"
                "1. Switches to Balanced power & whisper-quiet cooling for comfortable daily browsing.\n"
                "2. Disables background Game DVR for stutter-free movie streaming, YouTube & social media.\n"
                "3. Flushes DNS & cleans temp caches with an automatic reversible snapshot.",
            ),
            "actions": [
                {"label": L("🌿 Dengeli Kapsülü Başlat", "🌿 Launch Balanced Capsule"), "action": "run_capsule", "payload": CAPSULE_BALANCED},
                {"label": L("◫ C: Tarayıcı Önbelleklerini Gör", "◫ View C: Browser Caches"), "action": "nav", "payload": "cleanup"},
            ],
        }

    # 6) Video Kurgu / Editing
    if low.startswith("/editing") or any(k in low for k in ("editing", "kurgu", "premiere", "davinci", "resolve", "blender", "photoshop", "render")):
        return {
            "reply": L(
                f"🎬 Video Kurgu & Render Optimizasyon Planı (C: Boş: {c_free_str} • RAM: {ram_val}):\n"
                "1. Editing Kapsülü ile Yüksek Performans güç planı ve stabil zamanlayıcı ayarı uygula.\n"
                "2. C: diskindeki %TEMP% ve GPU shader önbelleklerini temizleyerek scratch disk alanı aç.\n"
                "3. Proje klasörlerin (.dra / MediaFiles / Projects) Core Optimizer tarafından otomatik KORUNUR — asla silinmez.",
                f"🎬 Video Editing & Render Plan (C: Free: {c_free_str} • RAM: {ram_val}):\n"
                "1. Launch the Editing Capsule for High Performance power and smooth timeline playback.\n"
                "2. Clear C: temp & shader caches to free scratch disk space.\n"
                "3. Your project archives (.dra / MediaFiles / Projects) are automatically PROTECTED.",
            ),
            "actions": [
                {"label": L("🎬 Editing Kapsülünü Başlat", "🎬 Launch Editing Capsule"), "action": "run_capsule", "payload": CAPSULE_EDITING},
                {"label": L("◫ C: Önbellekleri İncele", "◫ Review C: Caches"), "action": "nav", "payload": "cleanup"},
            ],
        }

    # 7) Workstation / Kodlama
    if low.startswith("/workstation") or any(k in low for k in ("workstation", "iş istasyonu", "kodlama", "yazılım")):
        return {
            "reply": L(
                f"💻 Workstation & Kodlama Planı (CPU: {cpu_val} • RAM: {ram_val}):\n"
                "• Uzun IDE ve çoklu tarayıcı seansları için hızlı Cloudflare/Google DNS, temiz geliştirici önbellekleri ve dengeli çoklu görev ayarı uygulanır.\n"
                "• İşlem öncesi otomatik snapshot kaydedilir.",
                f"💻 Workstation & Coding Plan (CPU: {cpu_val} • RAM: {ram_val}):\n"
                "• Applies fast DNS, cleans temp bloat, and tunes steady multitasking for IDEs & heavy browser sessions.\n"
                "• Automatic snapshot saved first.",
            ),
            "actions": [
                {"label": L("💻 Workstation Kapsülünü Başlat", "💻 Launch Workstation Capsule"), "action": "run_capsule", "payload": CAPSULE_WORKSTATION},
            ],
        }

    # 8) Yedek & Geri Al
    if low.startswith(("/gerial", "/revert", "/yedek", "/backup")) or any(k in low for k in ("geri al", "yedek", "revert", "backup", "undo")):
        snaps = list_backup_snapshots()
        c_bks = [b for b in list_disk_cleanup_backups() if not b.reverted and not b.purged]
        latest_s = f"\n• Son ayar yedeği: {snaps[0].label} ({snaps[0].created_at})" if snaps else ""
        latest_c = f"\n• Son C: temizlik yedeği: {c_bks[0].label} ({format_bytes(c_bks[0].total_bytes)})" if c_bks else ""
        return {
            "reply": L(
                f"↺ Yedek & Geri Al Durumun:\n• {len(snaps)} sistem ayarı snapshot'ı\n• {len(c_bks)} geri alınabilir C: temizlik yedeği{latest_s}{latest_c}\n\n"
                "İstediğin herhangi bir değişikliği tek tıkla orijinal haline döndürebilirsin.",
                f"↺ Your Backup & Revert Vault:\n• {len(snaps)} system settings snapshot(s)\n• {len(c_bks)} undoable C: disk cleanup backup(s){latest_s}{latest_c}\n\n"
                "Restore any change back to original in one click.",
            ),
            "actions": [
                {"label": L("↺ Yedek & Geri Al Merkezini Aç", "↺ Open Backup & Revert"), "action": "nav", "payload": "backups"},
            ],
        }

    # 9) Donanım Profili
    if low.startswith(("/donanim", "/specs")) or any(k in low for k in ("donanım", "donanim", "cpu", "specs", "hardware", "özellik")):
        hw = (
            f"• CPU: {specs.cpu_name}\n• GPU: {specs.gpu_name}\n• RAM: {specs.ram_total}\n• Anakart: {specs.motherboard}\n• BIOS: {specs.bios_version}\n• OS: {specs.os_version}"
            if specs
            else L("Donanım profili okunuyor...", "Reading hardware specs...")
        )
        return {
            "reply": L(
                f"◈ Canlı Donanım Profilin:\n{hw}\n\nAnlık Yük: CPU {cpu_val} • RAM {ram_val} • C: Boş {c_free_str}",
                f"◈ Live Hardware Profile:\n{hw}\n\nLive Load: CPU {cpu_val} • RAM {ram_val} • C: Free {c_free_str}",
            ),
            "actions": [{"label": L("◈ Donanım Sekmesini Aç", "◈ Open Hardware Specs"), "action": "open_tool", "payload": "specs"}],
        }

    # 10) Neden Yavaş / Kapsamlı Kişisel AI Öneri Raporu (En Spesifik Teşhis!)
    th = read_thermal_snapshot(check_wmi=False)
    score = scan.health_score if scan else None
    actionable = [f for f in (scan.findings if scan else []) if f.action_type != "none" and f.rec_id not in state.applied_finding_ids]
    top_issues = "\n".join(f"  {i}. [{f.impact}] {f.title}" for i, f in enumerate(actionable[:4], start=1))
    top_proc_str = f"{top_ram[0][0]} ({top_ram[0][1]:.0f} MB)" if top_ram else "—"
    gpu_t_str = f"{th.gpu_temp_c:.0f} °C" if th.gpu_temp_c is not None else "—"

    if actionable:
        return {
            "reply": L(
                f"✦ Bilgisayarına Özel Canlı AI Teşhis & Öneri Raporu (Sağlık: %{score}):\n\n"
                f"📊 Canlı Durum: CPU {cpu_val} ({th.cpu_temp_c:.0f} °C) • GPU {gpu_t_str} • Anakart {th.mobo_temp_c:.0f} °C • RAM {ram_val} (En yoğun: {top_proc_str}) • C: Boş {c_free_str}\n\n"
                f"🎯 Öncelikli {len(actionable[:4])} Spesifik Bulgu:\n{top_issues}\n\n"
                "💡 Tavsiyem: Aşağıdaki 'AI Sağlık Çözüm Planı'na bas; her adımı tek tek onayına sunup tamamını senin yerine otomatik ve %100 geri alınabilir şekilde çözeyim.",
                f"✦ Personalized Live AI Diagnostic & Recommendation Report (Health: {score}%):\n\n"
                f"📊 Live Telemetry: CPU {cpu_val} ({th.cpu_temp_c:.0f} °C) • GPU {gpu_t_str} • Mobo {th.mobo_temp_c:.0f} °C • RAM {ram_val} (Top: {top_proc_str}) • C: Free {c_free_str}\n\n"
                f"🎯 Top {len(actionable[:4])} Specific Bottlenecks:\n{top_issues}\n\n"
                "💡 My Advice: Click 'AI Health Fix Plan' below — I'll walk you through each step and auto-fix them 100% reversibly upon your approval.",
            ),
            "actions": [
                {"label": L("✦ AI Çözüm Planını Aç & Uygula", "✦ Open AI Fix Plan & Apply"), "action": "open_health_modal", "payload": ""},
                {"label": L("◫ C: Disk Temizleme", "◫ C: Disk Cleanup"), "action": "nav", "payload": "cleanup"},
                {"label": L("◐ Isı & Fan Kontrol", "◐ Thermal & Fan"), "action": "open_tool", "payload": "thermal"},
            ],
        }

    return {
        "reply": L(
            f"✦ Canlı Sistem Raporu (Sağlık: %{score or '—'}):\n"
            f"• CPU {cpu_val} ({th.cpu_temp_c:.0f} °C) • GPU {gpu_t_str} • Anakart {th.mobo_temp_c:.0f} °C\n"
            f"• RAM {ram_val} (En yoğun: {top_proc_str}) • C: Boş {c_free_str}\n\n"
            "Şu an kritik bir sorun görünmüyor! Oyun/kurgu öncesi kapsül başlatabilir veya taze sistem taraması çalıştırabilirsin.",
            f"✦ Live System Report (Health: {score or '—'}%):\n"
            f"• CPU {cpu_val} ({th.cpu_temp_c:.0f} °C) • GPU {gpu_t_str} • Mobo {th.mobo_temp_c:.0f} °C\n"
            f"• RAM {ram_val} (Top: {top_proc_str}) • C: Free {c_free_str}\n\n"
            "No critical issues right now! You can launch a Performance Capsule or run a fresh Smart Scan.",
        ),
        "actions": [
            {"label": L("⟳ Yeni Sistem Taraması", "⟳ Run Smart Scan"), "action": "start_scan", "payload": ""},
            {"label": L("🎮 Gaming Kapsülü", "🎮 Gaming Capsule"), "action": "run_capsule", "payload": CAPSULE_GAMING},
        ],
    }


def create_server(state: CoreOptimizerState, session_token: str) -> ThreadingHTTPServer:
    web_root = _resource_path("web")

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, format: str, *args: Any) -> None:
            return

        def _send_json(self, data: Any, status: int = 200) -> None:
            raw = json.dumps(data, ensure_ascii=False).encode("utf-8")
            self.send_response(status)
            self.send_header("Content-Type", "application/json; charset=utf-8")
            self.send_header("Content-Length", str(len(raw)))
            self.send_header("Cache-Control", "no-store")
            self.end_headers()
            self.wfile.write(raw)

        def _check_token(self) -> bool:
            hdr_tok = self.headers.get("X-CoreOptimizer-Token", "")
            parsed = urllib.parse.urlparse(self.path)
            qs = urllib.parse.parse_qs(parsed.query)
            q_tok = (qs.get("token") or [""])[0]
            return secrets.compare_digest(hdr_tok, session_token) or secrets.compare_digest(q_tok, session_token)

        def _read_body(self) -> Dict[str, Any]:
            try:
                length = int(self.headers.get("Content-Length", "0"))
                if length <= 0:
                    return {}
                raw = self.rfile.read(length)
                obj = json.loads(raw.decode("utf-8"))
                return obj if isinstance(obj, dict) else {}
            except Exception:
                return {}

        def do_GET(self) -> None:
            state.touch()
            parsed = urllib.parse.urlparse(self.path)
            path = parsed.path

            if path.startswith("/api/"):
                if not self._check_token():
                    self._send_json({"error": "Unauthorized"}, 401)
                    return
                try:
                    self._handle_api_get(path, urllib.parse.parse_qs(parsed.query))
                except Exception as exc:
                    self._send_json({"ok": False, "error": str(exc)}, 500)
                return

            # Statik web dosyaları (web/index.html, styles.css, app.js)
            rel = "index.html" if path in ("/", "") else path.lstrip("/")
            if ".." in rel:
                self.send_error(HTTPStatus.FORBIDDEN)
                return
            fpath = web_root / rel
            if not fpath.exists() or not fpath.is_file():
                self.send_error(HTTPStatus.NOT_FOUND)
                return
            mime, _ = mimetypes.guess_type(str(fpath))
            raw = fpath.read_bytes()
            self.send_response(200)
            self.send_header("Content-Type", f"{mime or 'application/octet-stream'}; charset=utf-8")
            self.send_header("Content-Length", str(len(raw)))
            self.send_header("Cache-Control", "no-store")
            self.end_headers()
            self.wfile.write(raw)

        def do_POST(self) -> None:
            state.touch()
            parsed = urllib.parse.urlparse(self.path)
            path = parsed.path
            if not self._check_token():
                self._send_json({"error": "Unauthorized"}, 401)
                return
            body = self._read_body()
            try:
                self._handle_api_post(path, body)
            except Exception as exc:
                self._send_json({"ok": False, "error": str(exc)}, 500)

        def _handle_api_get(self, path: str, qs: Dict[str, List[str]]) -> None:
            if path == "/api/bootstrap":
                drives = [asdict(d) for d in get_available_drives()]
                caps = [asdict(c) for c in get_capsule_specs()]
                metrics = [asdict(m) for m in get_live_system_metrics(non_blocking=True)]
                specs = asdict(state.system_specs) if state.system_specs else None
                self._send_json(
                    {
                        "lang": get_lang(),
                        "active_capsule_id": state.active_capsule_id,
                        "custom_apps": state.custom_apps,
                        "ai_profile": state.ai_profile,
                        "fan_profile": state.fan_profile,
                        "drives": drives,
                        "capsules": caps,
                        "metrics": metrics,
                        "specs": specs,
                        "scan": state.serialize_scan(),
                        "is_scanning": state.is_scanning,
                        "scan_pct": state.scan_pct,
                        "scan_msg": state.scan_msg,
                        "cleanup_items": state.serialize_cleanup_items(),
                        "backups": state.serialize_backups(),
                        "guard_enabled": state.guard_enabled,
                        "anomalies": state.serialize_anomalies(),
                        "completed_goals": sorted(state.completed_goal_ids),
                        "applied_finding_ids": sorted(state.applied_finding_ids),
                        "auto_capsule": state.serialize_auto_capsule(),
                    }
                )
                return

            if path == "/api/live":
                metrics = [asdict(m) for m in get_live_system_metrics(non_blocking=True)]
                procs = [{"name": n, "mb": round(mb, 1)} for n, mb in get_top_ram_processes(limit=5)]
                specs = asdict(state.system_specs) if state.system_specs else None
                gpu_t = state.watchdog._prev_gpu_temp if state.watchdog is not None else None
                gpu_w = state.watchdog._prev_gpu_power if state.watchdog is not None else None
                self._send_json(
                    {
                        "metrics": metrics,
                        "top_ram": procs,
                        "specs": specs,
                        "gpu_temp_c": gpu_t,
                        "gpu_power_w": gpu_w,
                        "is_scanning": state.is_scanning,
                        "scan_pct": state.scan_pct,
                        "scan_msg": state.scan_msg,
                        "scan_path": state.scan_path,
                        "scan_status": state.scan_status,
                        "has_scan": state.scan_result is not None,
                        "guard_enabled": state.guard_enabled,
                        "anomalies": state.serialize_anomalies(),
                        "active_capsule_id": state.active_capsule_id,
                        "auto_capsule": state.serialize_auto_capsule(),
                    }
                )
                return

            if path == "/api/scan/result":
                self._send_json(
                    {
                        "is_scanning": state.is_scanning,
                        "scan_pct": state.scan_pct,
                        "scan_msg": state.scan_msg,
                        "scan": state.serialize_scan(),
                        "cleanup_items": state.serialize_cleanup_items(),
                        "completed_goals": sorted(state.completed_goal_ids),
                        "applied_finding_ids": sorted(state.applied_finding_ids),
                    }
                )
                return

            if path == "/api/cleanup/scan":
                items = scan_c_drive_cleanup_items()
                with state.lock:
                    state.c_cleanup_items = items
                self._send_json(
                    {
                        "items": state.serialize_cleanup_items(),
                        "backups": state.serialize_backups(),
                    }
                )
                return

            if path == "/api/downloads/lifecycle":
                items = [asdict(it) for it in analyze_downloads_lifecycle(min_size_mb=15.0)]
                rec_bytes = sum(int(it["size_bytes"]) for it in items if it.get("default_selected"))
                self._send_json(
                    {
                        "ok": True,
                        "items": items,
                        "recommended_count": sum(1 for it in items if it.get("default_selected")),
                        "recommended_human": format_bytes(rec_bytes),
                        "protected_count": sum(1 for it in items if it.get("protected")),
                        "total_human": format_bytes(sum(int(it["size_bytes"]) for it in items)),
                    }
                )
                return

            if path == "/api/dns/status":
                self._send_json(get_smart_dns_status())
                return

            if path == "/api/backups":
                self._send_json(state.serialize_backups())
                return

            if path == "/api/apps/discover":
                discovered = [{"label": lbl, "exe": exe} for lbl, exe in discover_user_apps()]
                self._send_json({"apps": discovered, "selected": state.custom_apps})
                return

            if path == "/api/tools/bloatware":
                clusters, svc_cnt, defender_ok = get_villain_radar()
                villains = [asdict(v) for v in clusters]
                dev_items = []
                for d in scan_dev_disk_inventory():
                    row = asdict(d)
                    row["size_human"] = format_bytes(d.total_bytes)
                    dev_items.append(row)
                self._send_json(
                    {
                        "villains": villains,
                        "running_services": svc_cnt,
                        "defender_enabled": defender_ok,
                        "dev_disks": dev_items,
                    }
                )
                return

            if path == "/api/tools/optimizer":
                raw_prof = (qs.get("profile") or [state.ai_profile])[0]
                prof = normalize_profile_key(raw_prof)
                state.ai_profile = prof
                snap = analyze_ai_optimizations(prof, state.system_specs, state.scan_result)
                state.ai_snapshot = snap
                self._send_json(asdict(snap))
                return

            if path == "/api/tools/thermal":
                snap = read_thermal_snapshot(check_wmi=True)
                pts = _FAN_CURVE_PROFILES.get(state.fan_profile, _FAN_CURVE_PROFILES["Otomatik"])
                self._send_json({"snapshot": asdict(snap), "profile": state.fan_profile, "curve_points": pts})
                return

            if path == "/api/tools/integrity":
                try:
                    rep = run_windows_integrity_scan()
                    state.integrity_report = rep
                    payload = asdict(rep)
                    payload["summary"] = asdict(summarize_integrity_report(rep))
                    payload["ok"] = True
                    self._send_json(payload)
                except Exception as exc:
                    _APP_LOG.warning("Sistem bütünlüğü taraması hatası: %s", exc)
                    self._send_json(
                        {
                            "ok": False,
                            "error": L(
                                f"Sistem bütünlüğü taraması sırasında hata oluştu: {exc}",
                                f"System integrity scan failed: {exc}",
                            ),
                        },
                        500,
                    )
                return

            if path == "/api/tools/drivers":
                try:
                    mobo = state.system_specs.motherboard if state.system_specs else ""
                    rep = run_driver_scan(motherboard=mobo)
                    state.driver_report = rep
                    payload = asdict(rep)
                    payload["ok"] = True
                    self._send_json(payload)
                except Exception as exc:
                    _APP_LOG.warning("Sürücü taraması hatası: %s", exc)
                    self._send_json(
                        {
                            "ok": False,
                            "error": L(
                                f"Sürücü güncellik taraması sırasında hata oluştu: {exc}",
                                f"Driver freshness scan failed: {exc}",
                            ),
                        },
                        500,
                    )
                return

            self._send_json({"error": "Not found"}, 404)

        def _handle_api_post(self, path: str, body: Dict[str, Any]) -> None:
            if path == "/api/shutdown":
                state.shutdown_requested = True
                self._send_json({"ok": True})
                return

            if path == "/api/language":
                lang = LANG_EN if str(body.get("lang", "tr")).lower().startswith("en") else LANG_TR
                set_lang(lang)
                save_settings({"language": lang})
                self._send_json(
                    {
                        "ok": True,
                        "lang": lang,
                        "capsules": [asdict(c) for c in get_capsule_specs()],
                        "scan": state.serialize_scan(),
                        "cleanup_items": state.serialize_cleanup_items(),
                    }
                )
                return

            if path == "/api/scan/start":
                started = state.start_scan()
                self._send_json({"ok": True, "started": started})
                return

            if path == "/api/quick-health/run":
                ids = [str(x) for x in body.get("selected_ids", []) if str(x).strip()]
                ok, msg, snap = run_quick_health_fix(ids, state.scan_result)
                with state.lock:
                    for cid in ids:
                        state.completed_goal_ids.add(cid)
                state.persist_fixes_state()
                self._send_json(
                    {
                        "ok": ok,
                        "message": msg,
                        "snapshot": asdict(snap),
                        "backups": state.serialize_backups(),
                        "completed_goals": sorted(state.completed_goal_ids),
                        "scan": state.serialize_scan(),
                    }
                )
                return

            if path == "/api/capsule/preview":
                cid = str(body.get("capsule_id", CAPSULE_GAMING))
                custom = body.get("custom_apps")
                apps = [str(x) for x in custom if str(x).strip()] if isinstance(custom, list) else state.custom_apps
                prev = preview_capsule_changes(cid, state.scan_result, apps)
                self._send_json({"ok": True, "preview": asdict(prev)})
                return

            if path == "/api/capsule/run":
                cid = str(body.get("capsule_id", CAPSULE_GAMING))
                custom = body.get("custom_apps")
                if isinstance(custom, list):
                    state.custom_apps = [str(x) for x in custom if str(x).strip()]
                    save_settings({"custom_capsule_apps": state.custom_apps})
                res = run_capsule(cid, state.scan_result, state.custom_apps)
                state.active_capsule_id = cid
                if state.auto_capsule_watcher is not None:
                    state.auto_capsule_watcher.notify_manual_override(cid)
                state.persist_fixes_state()
                delta = compute_capsule_delta(res)
                self._send_json(
                    {
                        "ok": res.ok,
                        "summary": res.summary,
                        "actions_taken": list(res.changes),
                        "ram_delta_mb": delta.ram_delta_mb,
                        "disk_delta_mb": delta.disk_delta_mb,
                        "delta": asdict(delta),
                        "snapshot_id": res.snapshot.snapshot_id,
                        "active_capsule_id": state.active_capsule_id,
                        "auto_capsule": state.serialize_auto_capsule(),
                        "backups": state.serialize_backups(),
                    }
                )
                return

            if path == "/api/auto-capsule/config":
                if state.auto_capsule_watcher is None:
                    self._send_json({"ok": False, "error": "Watcher unavailable"}, 500)
                    return
                updated = state.auto_capsule_watcher.update_config(
                    enabled=body.get("enabled") if "enabled" in body else None,
                    mode=body.get("mode") if "mode" in body else None,
                    revert_enabled=body.get("revert_enabled") if "revert_enabled" in body else None,
                    cooldown_sec=body.get("cooldown_sec") if "cooldown_sec" in body else None,
                    revert_delay_sec=body.get("revert_delay_sec") if "revert_delay_sec" in body else None,
                )
                self._send_json({"ok": True, "auto_capsule": updated})
                return

            if path == "/api/auto-capsule/revert-now":
                if state.auto_capsule_watcher is None:
                    self._send_json({"ok": False, "message": L("İzleyici bulunamadı.", "Watcher unavailable.")})
                    return
                ok_rev, msg_rev = state.auto_capsule_watcher.revert_active_now()
                self._send_json(
                    {
                        "ok": ok_rev,
                        "message": msg_rev,
                        "active_capsule_id": state.active_capsule_id,
                        "auto_capsule": state.serialize_auto_capsule(),
                        "backups": state.serialize_backups(),
                    }
                )
                return

            if path == "/api/apps/custom":
                apps = [str(x) for x in body.get("apps", []) if str(x).strip()]
                state.custom_apps = apps
                save_settings({"custom_capsule_apps": apps})
                self._send_json({"ok": True, "selected": apps})
                return

            if path == "/api/cleanup/clean":
                ids = set(str(x) for x in body.get("item_ids", []))
                with state.lock:
                    targets = [it for it in state.c_cleanup_items if it.item_id in ids]
                label = str(body.get("label", ""))
                bk, moved, freed, skipped = clean_disk_items_reversible(targets, label=label)
                fresh = scan_c_drive_cleanup_items()
                with state.lock:
                    state.c_cleanup_items = fresh
                self._send_json(
                    {
                        "ok": moved > 0,
                        "moved": moved,
                        "freed_bytes": freed,
                        "freed_human": format_bytes(freed),
                        "skipped_locked": skipped,
                        "backup": asdict(bk) if bk else None,
                        "items": state.serialize_cleanup_items(),
                        "backups": state.serialize_backups(),
                    }
                )
                return

            if path == "/api/cleanup/restore":
                bid = str(body.get("batch_id", ""))
                if not bid:
                    active = [b for b in list_disk_cleanup_backups() if not b.reverted and not b.purged]
                    bid = active[0].batch_id if active else ""
                ok, msg, restored, rbytes = restore_disk_cleanup_backup(bid) if bid else (False, L("Aktif temizlik yedeği yok.", "No active cleanup backup."), 0, 0)
                fresh = scan_c_drive_cleanup_items()
                with state.lock:
                    state.c_cleanup_items = fresh
                self._send_json(
                    {
                        "ok": ok,
                        "message": msg,
                        "restored": restored,
                        "items": state.serialize_cleanup_items(),
                        "backups": state.serialize_backups(),
                    }
                )
                return

            if path == "/api/cleanup/purge":
                bid = str(body.get("batch_id", ""))
                ok, msg = purge_disk_cleanup_backup(bid)
                self._send_json({"ok": ok, "message": msg, "backups": state.serialize_backups()})
                return

            if path == "/api/downloads/recycle":
                raw_paths = [str(p) for p in body.get("paths", []) if str(p).strip()]
                item_ids = [str(i) for i in body.get("item_ids", [])]
                dl_root = os.path.normcase(os.path.abspath(str(Path.home() / "Downloads")))
                valid_paths: List[str] = []
                for p in raw_paths:
                    abs_p = os.path.normcase(os.path.abspath(p))
                    if abs_p.startswith(dl_root + os.sep) and os.path.isfile(p):
                        valid_paths.append(p)
                if not valid_paths:
                    self._send_json({"ok": False, "moved": 0, "freed_human": "0 B", "failed": len(raw_paths)})
                    return
                moved, freed, failed = send_to_recycle_bin(valid_paths)
                failed_set = set(failed)
                moved_paths = [p for p in valid_paths if p not in failed_set]
                if moved_paths:
                    log_recycled_files(
                        moved_paths,
                        freed,
                        source_label=L("İndirilenler Yaşam Döngüsü Temizliği", "Downloads Lifecycle Cleanup"),
                    )
                with state.lock:
                    for idx, p in enumerate(raw_paths):
                        if p in moved_paths and idx < len(item_ids):
                            state.recycled_download_ids.add(item_ids[idx])
                fresh_dl = [asdict(it) for it in analyze_downloads_lifecycle(min_size_mb=15.0)]
                self._send_json(
                    {
                        "ok": moved > 0,
                        "moved": moved,
                        "freed_human": format_bytes(freed),
                        "failed": len(failed),
                        "items": fresh_dl,
                        "scan": state.serialize_scan(),
                        "backups": state.serialize_backups(),
                    }
                )
                return

            if path == "/api/duplicates/recycle":
                paths = [str(p) for p in body.get("paths", [])]
                item_ids = [str(i) for i in body.get("item_ids", [])]
                moved, freed, failed = send_to_recycle_bin(paths)
                failed_set = set(failed)
                moved_paths = [p for p in paths if p not in failed_set]
                if moved_paths:
                    log_recycled_files(moved_paths, freed)
                with state.lock:
                    for idx, p in enumerate(paths):
                        if p not in failed_set and idx < len(item_ids):
                            state.dismissed_dup_ids.add(item_ids[idx])
                self._send_json(
                    {
                        "ok": moved > 0,
                        "moved": moved,
                        "freed_human": format_bytes(freed),
                        "failed": len(failed),
                        "scan": state.serialize_scan(),
                        "backups": state.serialize_backups(),
                    }
                )
                return

            if path == "/api/findings/plan":
                rec_ids = body.get("rec_ids")
                scan = state.scan_result
                target_findings: List[DiagnosticFinding] = []
                if scan is not None:
                    if isinstance(rec_ids, list) and rec_ids:
                        wanted = set(str(x) for x in rec_ids)
                        target_findings = [f for f in scan.findings if f.rec_id in wanted]
                    else:
                        target_findings = [
                            f for f in scan.findings
                            if f.action_type != "none" and f.rec_id not in state.applied_finding_ids
                        ]
                plans = []
                for f in target_findings:
                    p = describe_finding_auto_fix(f, scan)
                    plans.append(
                        {
                            "rec_id": f.rec_id,
                            "category": f.category,
                            "impact": f.impact,
                            "finding_title": f.title,
                            "action_title": p.action_title,
                            "steps": list(p.steps),
                            "safety_note": p.safety_note,
                        }
                    )
                self._send_json(
                    {
                        "health_score": scan.health_score if scan else None,
                        "has_scan": scan is not None,
                        "plans": plans,
                    }
                )
                return

            if path == "/api/findings/execute":
                rec_id = str(body.get("rec_id", ""))
                scan = state.scan_result
                target: Optional[DiagnosticFinding] = None
                if scan is not None:
                    target = next((f for f in scan.findings if f.rec_id == rec_id), None)
                if target is None:
                    target = DiagnosticFinding(
                        rec_id=rec_id or "find_ram_high",
                        category="Durum",
                        title=L("Koruyucu RAM & Önbellek Tazeleme", "Preventive RAM & Cache Refresh"),
                        impact="İyi",
                        description="",
                        action_type="open_taskmgr",
                    )
                ok, msg = execute_finding_auto_fix(target, scan)
                if ok and target.rec_id:
                    with state.lock:
                        state.applied_finding_ids.add(target.rec_id)
                    state.persist_fixes_state()
                self._send_json(
                    {
                        "ok": ok,
                        "rec_id": target.rec_id,
                        "message": msg,
                        "scan": state.serialize_scan(),
                        "applied_finding_ids": sorted(state.applied_finding_ids),
                        "backups": state.serialize_backups(),
                    }
                )
                return

            if path == "/api/dns/benchmark":
                bench = run_smart_dns_benchmark()
                self._send_json(bench)
                return

            if path == "/api/dns/apply":
                ok, msg, sid, status = apply_smart_dns_provider(
                    provider_id=str(body.get("provider_id", "")).strip() or None,
                    primary=str(body.get("primary", "")).strip(),
                    secondary=str(body.get("secondary", "")).strip(),
                    label=str(body.get("label", "")).strip(),
                )
                self._send_json(
                    {
                        "ok": ok,
                        "message": msg,
                        "snapshot_id": sid,
                        "status": status,
                        "backups": state.serialize_backups(),
                    }
                )
                return

            if path == "/api/dns/revert":
                ok, msg, status = revert_smart_dns(
                    snapshot_id=str(body.get("snapshot_id", "")).strip(),
                    to_auto=bool(body.get("to_auto", False)),
                )
                self._send_json(
                    {
                        "ok": ok,
                        "message": msg,
                        "status": status,
                        "backups": state.serialize_backups(),
                    }
                )
                return

            if path == "/api/dns/flush":
                ok, msg = flush_dns_cache()
                self._send_json({"ok": ok, "message": msg})
                return

            if path == "/api/backups/create":
                snap = create_backup_snapshot(
                    label=L("💾 Manuel Sistem Yedeği", "💾 Manual System Snapshot"),
                    capsule_id="manual",
                    changes_summary=[L("Kullanıcı tarafından kaydedilen güvenli geri dönüş noktası", "User-created safe restore point")],
                )
                self._send_json({"ok": True, "snapshot": asdict(snap), "backups": state.serialize_backups()})
                return

            if path == "/api/backups/restore":
                sid = str(body.get("snapshot_id", ""))
                snaps = list_backup_snapshots()
                if not sid:
                    sid = snaps[0].snapshot_id if snaps else ""
                target_snap = next((s for s in snaps if s.snapshot_id == sid), None)
                ok, msg = restore_backup_snapshot(sid) if sid else (False, L("Yedek bulunamadı.", "No snapshot found."))
                if ok and target_snap is not None:
                    with state.lock:
                        if target_snap.capsule_id == "quick_check":
                            state.completed_goal_ids.clear()
                        elif target_snap.capsule_id == state.active_capsule_id:
                            state.active_capsule_id = ""
                        elif target_snap.capsule_id in ("fine_tuning", "finding_auto_fix") or target_snap.capsule_id.startswith("finding"):
                            state.applied_finding_ids.clear()
                            state.applied_opt_ids.clear()
                    state.persist_fixes_state()
                    if state.auto_capsule_watcher is not None:
                        state.auto_capsule_watcher.notify_manual_revert(sid)
                self._send_json(
                    {
                        "ok": ok,
                        "message": msg,
                        "active_capsule_id": state.active_capsule_id,
                        "completed_goals": sorted(state.completed_goal_ids),
                        "auto_capsule": state.serialize_auto_capsule(),
                        "scan": state.serialize_scan(),
                        "backups": state.serialize_backups(),
                    }
                )
                return

            if path == "/api/backups/delete":
                sid = str(body.get("snapshot_id", ""))
                delete_backup_snapshot(sid)
                self._send_json({"ok": True, "backups": state.serialize_backups()})
                return

            if path == "/api/backups/open-recycle":
                open_windows_recycle_bin()
                self._send_json({"ok": True})
                return

            if path == "/api/ai/chat":
                prompt = str(body.get("message", ""))
                self._send_json(_process_ai_chat(state, prompt))
                return

            if path == "/api/tools/optimizer/preview":
                opt_id = str(body.get("opt_id", "")).strip() or None
                prof = str(body.get("profile", "")).strip() or state.ai_profile
                prev = preview_optimization_changes(
                    opt_id=opt_id,
                    profile_name=prof,
                    specs=state.system_specs,
                    scan_result=state.scan_result,
                )
                self._send_json({"ok": True, "preview": asdict(prev)})
                return

            if path == "/api/tools/optimizer/apply":
                opt_id = str(body.get("opt_id", ""))
                if state.ai_snapshot is None:
                    state.ai_snapshot = analyze_ai_optimizations(state.ai_profile, state.system_specs, state.scan_result)
                targets = (
                    [it for it in state.ai_snapshot.items if it.opt_id == opt_id]
                    if opt_id
                    else [it for it in state.ai_snapshot.items if not it.already_optimal and it.can_auto_apply]
                )
                if not targets:
                    self._send_json({"ok": True, "message": L("Tüm otomatik ayarlar zaten optimize!", "All automatic tweaks already optimal!")})
                    return
                b_snap = create_backup_snapshot(
                    label=L(f"İnce Ayar ({len(targets)} ayar)", f"Fine Tuning ({len(targets)} tweaks)"),
                    capsule_id="fine_tuning",
                )
                msgs = []
                for it in targets:
                    ok, msg = apply_ai_optimization(it, state.scan_result)
                    if ok:
                        msgs.append(f"{it.title}: {msg}")
                        with state.lock:
                            state.applied_opt_ids.add(it.opt_id)
                if msgs:
                    update_snapshot_changes(b_snap.snapshot_id, msgs)
                    state.persist_fixes_state()
                fresh = analyze_ai_optimizations(state.ai_profile, state.system_specs, state.scan_result)
                state.ai_snapshot = fresh
                self._send_json(
                    {
                        "ok": True,
                        "message": msgs[-1] if msgs else L("Ayarlar uygulandı.", "Settings applied."),
                        "snapshot": asdict(fresh),
                        "backups": state.serialize_backups(),
                    }
                )
                return

            if path == "/api/tools/fan-profile":
                prof = str(body.get("profile", "Otomatik"))
                state.fan_profile = prof
                state.persist_fixes_state()
                ok, msg = apply_windows_cooling_policy(active_cooling=(prof != "Sessiz"))
                pts = _FAN_CURVE_PROFILES.get(prof, _FAN_CURVE_PROFILES["Otomatik"])
                self._send_json({"ok": ok, "message": msg, "profile": prof, "curve_points": pts})
                return

            if path == "/api/tools/sfc":
                try:
                    launched = bool(launch_elevated_sfc_verify())
                    msg = (
                        L(
                            "Yönetici onaylı salt-okunur 'sfc /verifyonly' penceresi başlatıldı.",
                            "Elevated read-only 'sfc /verifyonly' console launched.",
                        )
                        if launched
                        else L(
                            "SFC doğrulaması başlatılamadı (UAC onayı iptal edilmiş olabilir).",
                            "Could not launch SFC verification (UAC prompt may have been declined).",
                        )
                    )
                    self._send_json({"ok": launched, "message": msg})
                except Exception as exc:
                    _APP_LOG.warning("SFC başlatma hatası: %s", exc)
                    self._send_json(
                        {
                            "ok": False,
                            "message": L(f"SFC başlatılırken hata oluştu: {exc}", f"Error launching SFC: {exc}"),
                        }
                    )
                return

            if path == "/api/tools/driver-url":
                provider = str(body.get("provider", ""))
                device = str(body.get("device_name", ""))
                category = str(body.get("category", ""))
                req_url = str(body.get("official_url", "")).strip()
                req_label = str(body.get("official_label", "")).strip()
                mobo = state.system_specs.motherboard if state.system_specs else ""
                url, label, hint = resolve_official_driver_source(
                    provider=provider,
                    device_name=device,
                    category=category,
                    motherboard=mobo,
                )
                if req_url.startswith(("https://", "http://")):
                    url = req_url
                if req_label:
                    label = req_label
                try:
                    opened = webbrowser.open(url)
                    if not opened:
                        raise RuntimeError(L("Varsayılan tarayıcı açılamadı.", "Default web browser could not be launched."))
                    self._send_json(
                        {
                            "ok": True,
                            "url": url,
                            "label": label,
                            "hint": hint,
                            "message": L(
                                f"Resmi sayfa açıldı: {label} ({url})",
                                f"Opened official page: {label} ({url})",
                            ),
                        }
                    )
                except Exception as exc:
                    _APP_LOG.warning("Resmi sürücü bağlantısı açılamadı (%s): %s", url, exc)
                    self._send_json(
                        {
                            "ok": False,
                            "url": url,
                            "label": label,
                            "error": L(
                                f"Resmi sayfa açılamadı ({label}): {exc}",
                                f"Could not open official page ({label}): {exc}",
                            ),
                        }
                    )
                return

            if path == "/api/anomalies/toggle":
                if "enabled" in body:
                    state.guard_enabled = bool(body.get("enabled"))
                else:
                    state.guard_enabled = not state.guard_enabled
                state.persist_fixes_state()
                if state.tray_controller is not None:
                    state.tray_controller.refresh_menu()
                self._send_json({"ok": True, "guard_enabled": state.guard_enabled})
                return

            if path == "/api/anomalies/test":
                if state.watchdog is not None:
                    alert = state.watchdog.trigger_test_alert()
                else:
                    alert = state.push_anomaly(
                        kind="test",
                        severity="warn",
                        title=L("Anlık Koruma Test Uyarısı", "Live Guard Test Alert"),
                        message=L(
                            "Sağ alt canlı uyarı sistemi aktif! Ani kasma, ısı yükselmesi veya voltaj/güç dalgalanması olduğunda burada anında bilgilendirileceksin.",
                            "Bottom-right live alert system is active! You will be notified instantly on lag spikes, thermal surges, or voltage/power drops.",
                        ),
                        metric_badge="CANLI TEST",
                        action_hint="open_tool:thermal",
                    )
                self._send_json({"ok": True, "alert": alert, "anomalies": state.serialize_anomalies()})
                return

            if path == "/api/anomalies/dismiss":
                aid = str(body.get("alert_id", ""))
                state.dismiss_anomaly(aid)
                self._send_json({"ok": True, "anomalies": state.serialize_anomalies()})
                return

            if path == "/api/window/minimize":
                if state.tray_controller is not None:
                    state.tray_controller.minimize_window()
                    self._send_json({"ok": True})
                else:
                    self._send_json({"ok": False})
                return

            if path == "/api/window/minimize-tray":
                if state.tray_controller is not None:
                    state.tray_controller.hide_to_tray()
                    self._send_json({"ok": True})
                else:
                    self._send_json({"ok": False})
                return

            if path == "/api/window/confirm-exit":
                state.shutdown_requested = True
                tray = state.tray_controller
                if tray is not None:
                    tray.quitting = True
                    threading.Timer(0.03, tray.exit_app).start()
                self._send_json({"ok": True})
                return

            self._send_json({"error": "Not found"}, 404)

    return ThreadingHTTPServer(("127.0.0.1", 0), Handler)


def _read_gpu_power_and_throttle() -> Tuple[Optional[float], Optional[float], Optional[float], int]:
    """NVIDIA GPU canlı sıcaklık (°C), güç (W), güç limiti (W) ve donanım kısıtlama bitmask'ini okur."""
    try:
        out = subprocess.check_output(
            [
                "nvidia-smi",
                "--query-gpu=temperature.gpu,power.draw,power.limit,clocks_throttle_reasons.active",
                "--format=csv,noheader,nounits",
            ],
            encoding="utf-8",
            errors="replace",
            stderr=subprocess.DEVNULL,
            timeout=1.8,
            startupinfo=hidden_startupinfo(),
            creationflags=subprocess.CREATE_NO_WINDOW if sys.platform.startswith("win") else 0,
        ).strip()
        if not out:
            return None, None, None, 0
        parts = [p.strip() for p in out.splitlines()[0].split(",")]
        if len(parts) < 4:
            return None, None, None, 0
        temp = float(parts[0]) if parts[0].replace(".", "", 1).isdigit() else None
        pwr = float(parts[1]) if parts[1].replace(".", "", 1).isdigit() else None
        lim = float(parts[2]) if parts[2].replace(".", "", 1).isdigit() else None
        raw_mask = parts[3]
        try:
            mask = int(raw_mask, 16) if raw_mask.lower().startswith("0x") else int(raw_mask)
        except ValueError:
            mask = 0
        return temp, pwr, lim, mask
    except Exception:
        return None, None, None, 0


def _find_top_cpu_culprit() -> str:
    """Anlık en yüksek CPU tüketen kullanıcı sürecini bulur."""
    best_name = ""
    best_pct = 0.0
    try:
        for proc in psutil.process_iter(["name", "cpu_percent"]):
            try:
                name = str(proc.info.get("name") or "")
                if not name or name.lower() in ("system idle process", "idle", "system"):
                    continue
                val = float(proc.info.get("cpu_percent") or 0.0)
                if val > best_pct:
                    best_pct = val
                    best_name = name
            except Exception:
                continue
    except Exception:
        pass
    return best_name


class SystemAnomalyWatchdog:
    """Arka planda düşük yükle (<%0.2 CPU) ani kasma, ısı yükselmesi, voltaj/güç dalgalanması ve disk tıkanmasını izler."""

    def __init__(self, state: CoreOptimizerState, interval_sec: float = 2.5, cooldown_sec: float = 90.0) -> None:
        self.state = state
        self.interval_sec = interval_sec
        self.cooldown_sec = cooldown_sec
        self._stop_evt = threading.Event()
        self._thread: Optional[threading.Thread] = None
        self._last_fired: Dict[str, float] = {}

        self._prev_cpu: Optional[float] = None
        self._prev_ram: Optional[float] = None
        self._prev_gpu_temp: Optional[float] = None
        self._prev_gpu_power: Optional[float] = None
        self._prev_cpu_temp: Optional[float] = None
        self._prev_disk_bytes: Optional[int] = None
        self._prev_ts: Optional[float] = None
        self._prev_ac_plugged: Optional[bool] = None
        self._high_cpu_streak: int = 0
        self._high_disk_streak: int = 0
        self._tick_count: int = 0

    def start(self) -> None:
        if self._thread is not None and self._thread.is_alive():
            return
        self._stop_evt.clear()
        self._thread = threading.Thread(target=self._loop, name="CoreOptimizerWatchdog", daemon=True)
        self._thread.start()

    def stop(self) -> None:
        self._stop_evt.set()

    def _can_fire(self, kind: str, now: float) -> bool:
        last = self._last_fired.get(kind)
        if last is not None and (now - last) < self.cooldown_sec:
            return False
        self._last_fired[kind] = now
        return True

    def evaluate_sample(
        self,
        now: float,
        cpu_pct: float,
        ram_pct: float,
        gpu_temp: Optional[float],
        gpu_power: Optional[float],
        gpu_limit: Optional[float],
        throttle_mask: int,
        cpu_temp: Optional[float],
        mobo_temp: Optional[float],
        disk_mb_s: float,
        c_free_gb: Optional[float],
        ac_plugged: Optional[bool],
    ) -> List[Dict[str, Any]]:
        """Tek bir telemetri örneğini değerlendirir; tutarsızlık varsa uyarı üretir (birim test dostu)."""
        emitted: List[Dict[str, Any]] = []
        if not self.state.guard_enabled:
            self._update_baselines(cpu_pct, ram_pct, gpu_temp, gpu_power, cpu_temp, ac_plugged)
            return emitted

        # 1) Ani Kasma / CPU Yük Sıçraması
        if cpu_pct >= 92.0:
            self._high_cpu_streak += 1
        else:
            self._high_cpu_streak = 0
        cpu_jump = (cpu_pct - self._prev_cpu) if self._prev_cpu is not None else 0.0
        if (self._high_cpu_streak >= 2 or (cpu_jump >= 48.0 and cpu_pct >= 86.0)) and self._can_fire("cpu_spike", now):
            culprit = _find_top_cpu_culprit()
            who = f" ({culprit})" if culprit else ""
            emitted.append(
                self.state.push_anomaly(
                    kind="cpu_spike",
                    severity="critical",
                    title=L("Ani CPU Kasma / Yük Sıçraması!", "Sudden CPU Lag / Load Spike!"),
                    message=L(
                        f"İşlemci kullanımı aniden %{cpu_pct:.0f} seviyesine fırladı{who}. Arka plan yüklerini hafifletmek için AI çözümünü çalıştırabilirsin.",
                        f"CPU usage surged to {cpu_pct:.0f}%{who}. Run AI auto-fix to relieve background load.",
                    ),
                    metric_badge=f"CPU %{cpu_pct:.0f}",
                    action_hint="open_health_modal",
                )
            )

        # 2) RAM Bellek Sıkışması / Ani Sıçrama
        ram_jump = (ram_pct - self._prev_ram) if self._prev_ram is not None else 0.0
        if (ram_pct >= 88.0 or (ram_jump >= 14.0 and ram_pct >= 80.0)) and self._can_fire("ram_pressure", now):
            top = get_top_ram_processes(limit=1)
            who = f" — En yüksek: {top[0][0]} ({top[0][1]:.0f} MB)" if top else ""
            emitted.append(
                self.state.push_anomaly(
                    kind="ram_pressure",
                    severity="critical" if ram_pct >= 93.0 else "warn",
                    title=L("Yüksek RAM Baskısı / Ani Bellek Artışı", "High RAM Pressure / Memory Surge"),
                    message=L(
                        f"Sistem belleği %{ram_pct:.0f} doluluğa ulaştı{who}. Takılmaları önlemek için bellek ve önbellek temizliği önerilir.",
                        f"System memory reached {ram_pct:.0f}%{who}. Memory & cache relief is recommended to prevent stutter.",
                    ),
                    metric_badge=f"RAM %{ram_pct:.0f}",
                    action_hint="open_health_modal",
                )
            )

        # 3) Ani Isı Yükselmesi (GPU / CPU / Anakart)
        thermal_reasons: List[str] = []
        thermal_badge = ""
        if gpu_temp is not None:
            gpu_jump = (gpu_temp - self._prev_gpu_temp) if self._prev_gpu_temp is not None else 0.0
            if gpu_temp >= 82.0 or (gpu_jump >= 12.0 and gpu_temp >= 72.0):
                thermal_reasons.append(f"GPU {gpu_temp:.0f}°C")
                thermal_badge = f"GPU {gpu_temp:.0f}°C"
        if cpu_temp is not None:
            cpu_t_jump = (cpu_temp - self._prev_cpu_temp) if self._prev_cpu_temp is not None else 0.0
            if cpu_temp >= 85.0 or (cpu_t_jump >= 15.0 and cpu_temp >= 75.0):
                thermal_reasons.append(f"CPU {cpu_temp:.0f}°C")
                if not thermal_badge:
                    thermal_badge = f"CPU {cpu_temp:.0f}°C"
        if mobo_temp is not None and mobo_temp >= 68.0:
            thermal_reasons.append(L(f"Anakart {mobo_temp:.0f}°C", f"Mobo {mobo_temp:.0f}°C"))
            if not thermal_badge:
                thermal_badge = f"MB {mobo_temp:.0f}°C"

        if thermal_reasons and self._can_fire("thermal_spike", now):
            joined = ", ".join(thermal_reasons)
            emitted.append(
                self.state.push_anomaly(
                    kind="thermal_spike",
                    severity="critical",
                    title=L("Ani Sıcaklık Yükselmesi Tespit Edildi!", "Sudden Thermal Spike Detected!"),
                    message=L(
                        f"Kritik termal artış algılandı: {joined}. Fan profilini Performans/Turbo moduna geçirip soğutmayı güçlendirebilirsin.",
                        f"Critical thermal rise detected: {joined}. Switch fan curve to Performance/Turbo for stronger cooling.",
                    ),
                    metric_badge=thermal_badge,
                    action_hint="open_tool:thermal",
                )
            )

        # 4) Voltaj / Güç Dalgalanması & Donanım Kısıtlaması (NVIDIA Throttle + Watt Sıçrama/Düşüş + AC Güç Kesintisi)
        power_alert_msg = ""
        power_badge = ""
        # Bitmask: 0x08 HwSlowdown, 0x20 SwThermal, 0x40 HwThermal, 0x80 HwPowerBrakeSlowdown (external voltage/power drop)
        if throttle_mask & 0x80:
            power_alert_msg = L(
                f"GPU harici güç/voltaj düşüşü (HW Power Brake) algıladı! Anlık güç: {gpu_power or 0:.1f}W.",
                f"GPU detected external power/voltage drop (HW Power Brake)! Live power: {gpu_power or 0:.1f}W.",
            )
            power_badge = "VOLTAJ DÜŞÜŞÜ"
        elif throttle_mask & 0x08:
            power_alert_msg = L(
                f"Donanım kaynaklı güç/voltaj veya ısı kısıtlaması (HW Slowdown) tetiklendi ({gpu_power or 0:.1f}W).",
                f"Hardware power/voltage or thermal slowdown (HW Slowdown) triggered ({gpu_power or 0:.1f}W).",
            )
            power_badge = "HW SLOWDOWN"
        elif throttle_mask & (0x20 | 0x40):
            power_alert_msg = L(
                f"GPU aşırı ısı nedeniyle frekans/voltaj kısıtlamasına girdi ({gpu_temp or 0:.0f}°C).",
                f"GPU entered thermal frequency/voltage throttling ({gpu_temp or 0:.0f}°C).",
            )
            power_badge = "TERMAL KISIT"
        elif gpu_power is not None and self._prev_gpu_power is not None:
            delta_w = gpu_power - self._prev_gpu_power
            lim_w = gpu_limit or 200.0
            if delta_w >= 85.0 and gpu_power >= (lim_w * 0.94):
                power_alert_msg = L(
                    f"GPU güç tüketimi aniden +{delta_w:.0f}W fırlayarak sınıra dayandı ({gpu_power:.0f}W / {lim_w:.0f}W).",
                    f"GPU power surged by +{delta_w:.0f}W right to its limit ({gpu_power:.0f}W / {lim_w:.0f}W).",
                )
                power_badge = f"{gpu_power:.0f}W PEAK"
            elif self._prev_gpu_power >= 100.0 and delta_w <= -75.0 and gpu_power <= (self._prev_gpu_power * 0.35):
                power_alert_msg = L(
                    f"Yük altında ani güç/voltaj düşüşü algılandı ({self._prev_gpu_power:.0f}W → {gpu_power:.0f}W). Güç bağlantısı veya PSU dalgalanmasını kontrol et.",
                    f"Sharp power/voltage drop under load ({self._prev_gpu_power:.0f}W → {gpu_power:.0f}W). Check power delivery or PSU stability.",
                )
                power_badge = f"{delta_w:.0f}W DROP"

        if not power_alert_msg and self._prev_ac_plugged is True and ac_plugged is False:
            power_alert_msg = L(
                "Şebeke/adaptör gücü aniden kesildi (pil moduna geçildi). Performans ve voltaj profili düşebilir.",
                "AC power suddenly disconnected (switched to battery). Voltage and performance profile may drop.",
            )
            power_badge = "AC KESİNTİ"

        if power_alert_msg and self._can_fire("power_voltage", now):
            emitted.append(
                self.state.push_anomaly(
                    kind="power_voltage",
                    severity="critical",
                    title=L("Voltaj / Güç Dalgalanması Uyarısı!", "Voltage / Power Anomaly Alert!"),
                    message=power_alert_msg,
                    metric_badge=power_badge,
                    action_hint="open_tool:thermal",
                )
            )

        # 5) Disk I/O Tıkanması veya Kritik C: Alanı
        if disk_mb_s >= 350.0:
            self._high_disk_streak += 1
        else:
            self._high_disk_streak = 0
        if self._high_disk_streak >= 2 and self._can_fire("disk_stall", now):
            emitted.append(
                self.state.push_anomaly(
                    kind="disk_stall",
                    severity="warn",
                    title=L("Yoğun Disk I/O — Olası Sistem Takılması", "Heavy Disk I/O — Potential Stutter"),
                    message=L(
                        f"Disk aktarım hızı anlık {disk_mb_s:.0f} MB/sn seviyesinde kilitlendi. Arka plan güncellemeleri veya önbellek şişmesi kasma yaratabilir.",
                        f"Disk throughput spiked to {disk_mb_s:.0f} MB/s. Background indexing or cache bloat may cause stutter.",
                    ),
                    metric_badge=f"{disk_mb_s:.0f} MB/s",
                    action_hint="nav:cleanup",
                )
            )
        elif c_free_gb is not None and c_free_gb < 8.0 and self._can_fire("disk_space", now):
            emitted.append(
                self.state.push_anomaly(
                    kind="disk_space",
                    severity="critical",
                    title=L("C: Diskinde Kritik Alan Azalması!", "Critical Low Free Space on C:!"),
                    message=L(
                        f"C: sürücüsünde yalnızca {c_free_gb:.1f} GB boş alan kaldı. Windows takılmalarını önlemek için C: Disk Temizleme'yi çalıştır.",
                        f"Only {c_free_gb:.1f} GB free left on C:. Run C: Disk Cleanup to prevent Windows slowdowns.",
                    ),
                    metric_badge=f"C: {c_free_gb:.1f} GB",
                    action_hint="nav:cleanup",
                )
            )

        self._update_baselines(cpu_pct, ram_pct, gpu_temp, gpu_power, cpu_temp, ac_plugged)
        return emitted

    def _update_baselines(
        self,
        cpu_pct: float,
        ram_pct: float,
        gpu_temp: Optional[float],
        gpu_power: Optional[float],
        cpu_temp: Optional[float],
        ac_plugged: Optional[bool],
    ) -> None:
        self._prev_cpu = cpu_pct
        self._prev_ram = ram_pct
        if gpu_temp is not None:
            self._prev_gpu_temp = gpu_temp
        if gpu_power is not None:
            self._prev_gpu_power = gpu_power
        if cpu_temp is not None:
            self._prev_cpu_temp = cpu_temp
        if ac_plugged is not None:
            self._prev_ac_plugged = ac_plugged

    def trigger_test_alert(self) -> Dict[str, Any]:
        """Gerçek anlık sensör verilerini okuyarak sağ altta canlı test uyarısı tetikler."""
        cpu = psutil.cpu_percent(interval=None)
        ram = psutil.virtual_memory().percent
        g_temp, g_pwr, g_lim, _ = _read_gpu_power_and_throttle()
        gpu_txt = (
            f"GPU {g_temp:.0f}°C • {g_pwr:.1f}W/{g_lim:.0f}W"
            if (g_temp is not None and g_pwr is not None and g_lim is not None)
            else f"CPU %{cpu:.0f} • RAM %{ram:.0f}"
        )
        return self.state.push_anomaly(
            kind="test_live",
            severity="warn",
            title=L("Canlı Anomali Koruması Aktif (Test)", "Live Anomaly Guard Active (Test)"),
            message=L(
                f"Canlı sensörler izleniyor ({gpu_txt}, CPU %{cpu:.0f}, RAM %{ram:.0f}). Ani kasma, ısı yükselmesi veya voltaj/güç dalgalanmasında bu şekilde anında sağ altta uyarılacaksın.",
                f"Live sensors monitored ({gpu_txt}, CPU {cpu:.0f}%, RAM {ram:.0f}%). You will receive instant bottom-right alerts like this on lag spikes, heat surges, or voltage/power anomalies.",
            ),
            metric_badge=gpu_txt,
            action_hint="open_tool:thermal",
            notify_os=True,
        )

    def _loop(self) -> None:
        # İlk baz ölçümü al
        try:
            psutil.cpu_percent(interval=None)
            io0 = psutil.disk_io_counters()
            self._prev_disk_bytes = (io0.read_bytes + io0.write_bytes) if io0 else None
            self._prev_ts = time.monotonic()
        except Exception:
            pass

        while not self._stop_evt.wait(self.interval_sec):
            if self.state.shutdown_requested:
                break
            try:
                now = time.monotonic()
                self._tick_count += 1
                cpu_pct = float(psutil.cpu_percent(interval=None))
                ram_pct = float(psutil.virtual_memory().percent)

                # Disk I/O MB/sn
                disk_mb_s = 0.0
                try:
                    io_now = psutil.disk_io_counters()
                    if io_now and self._prev_disk_bytes is not None and self._prev_ts is not None:
                        dt = max(0.5, now - self._prev_ts)
                        tot = io_now.read_bytes + io_now.write_bytes
                        delta_b = max(0, tot - self._prev_disk_bytes)
                        disk_mb_s = (delta_b / (1024.0 * 1024.0)) / dt
                        self._prev_disk_bytes = tot
                    elif io_now:
                        self._prev_disk_bytes = io_now.read_bytes + io_now.write_bytes
                    self._prev_ts = now
                except Exception:
                    pass

                # GPU sıcaklık, güç (W), güç limiti ve donanım kısıtlama bitmask'i (her 2 tick = 5 sn)
                gpu_temp: Optional[float] = self._prev_gpu_temp
                gpu_power: Optional[float] = self._prev_gpu_power
                gpu_limit: Optional[float] = None
                throttle_mask = 0
                if self._tick_count % 2 == 1:
                    gpu_temp, gpu_power, gpu_limit, throttle_mask = _read_gpu_power_and_throttle()

                # CPU / Anakart sıcaklığı (her 6 tick = 15 sn WMI yoklaması olmadan hafif okuma)
                cpu_temp: Optional[float] = None
                mobo_temp: Optional[float] = None
                if self._tick_count % 6 == 0:
                    try:
                        tsnap = read_thermal_snapshot(check_wmi=False)
                        cpu_temp = tsnap.cpu_temp_c
                        mobo_temp = tsnap.mobo_temp_c
                    except Exception:
                        pass

                # C: boş alan (her 12 tick = 30 sn)
                c_free_gb: Optional[float] = None
                if self._tick_count % 12 == 0:
                    try:
                        c_free_gb = psutil.disk_usage("C:\\").free / (1024.0 ** 3)
                    except Exception:
                        pass

                # Batarya / AC güç bağlantısı kontrolü
                ac_plugged: Optional[bool] = None
                try:
                    bat = psutil.sensors_battery()
                    if bat is not None:
                        ac_plugged = bool(bat.power_plugged)
                except Exception:
                    pass

                # İlk tick yalnızca referans baz çizgisini doldurur
                if self._tick_count == 1:
                    self._update_baselines(cpu_pct, ram_pct, gpu_temp, gpu_power, cpu_temp, ac_plugged)
                    continue

                self.evaluate_sample(
                    now=now,
                    cpu_pct=cpu_pct,
                    ram_pct=ram_pct,
                    gpu_temp=gpu_temp,
                    gpu_power=gpu_power,
                    gpu_limit=gpu_limit,
                    throttle_mask=throttle_mask,
                    cpu_temp=cpu_temp,
                    mobo_temp=mobo_temp,
                    disk_mb_s=disk_mb_s,
                    c_free_gb=c_free_gb,
                    ac_plugged=ac_plugged,
                )
            except Exception:
                pass


def _register_windows_aumid(app_id: str, display_name: str, ico_path: Path) -> None:
    """HKCU altına AppUserModelId kaydeder; Windows 10/11 sağ alt tepsi bildirimlerinin yutulmasını önler."""
    if not sys.platform.startswith("win"):
        return
    try:
        aumid_key = rf"Software\Classes\AppUserModelId\{app_id}"
        write_hkcu_str(aumid_key, "DisplayName", display_name)
        write_hkcu_str(aumid_key, "IconBackgroundColor", "FF030906")
        write_hkcu_dword(aumid_key, "ShowInSettings", 1)
        if ico_path and ico_path.exists():
            write_hkcu_str(aumid_key, "IconUri", str(ico_path.resolve()))
        notif_key = rf"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\{app_id}"
        write_hkcu_dword(notif_key, "Enabled", 1)
        write_hkcu_dword(notif_key, "ShowInActionCenter", 1)
        write_hkcu_dword(notif_key, "AllowUrgentNotifications", 1)
    except Exception as exc:
        _APP_LOG.debug("Windows AUMID kaydı atlandı: %s", exc)


class DesktopTrayToastManager:
    """Sağ altta doğrudan Windows Gizli Simgeler (System Tray) üzerinde açılan,
    oyun/pencere odağını çalmayan (WS_EX_NOACTIVATE + TopMost) etkileşimli masaüstü bildirim yöneticisi."""

    def __init__(
        self,
        ico_path: Path,
        on_action: Optional[Callable[[str, str, str], None]] = None,
        on_dismiss: Optional[Callable[[str], None]] = None,
    ) -> None:
        self.ico_path = ico_path
        self._on_action = on_action
        self._on_dismiss = on_dismiss
        self._lock = threading.Lock()
        self._active_slots: Dict[int, Dict[str, Any]] = {}
        self._clr_ready: Optional[bool] = None

    def _ensure_clr(self) -> bool:
        if not sys.platform.startswith("win"):
            return False
        if self._clr_ready is not None:
            return self._clr_ready
        try:
            import clr  # type: ignore

            clr.AddReference("System.Windows.Forms")
            clr.AddReference("System.Drawing")
            self._clr_ready = True
        except Exception as exc:
            _APP_LOG.debug("WinForms masaüstü bildirimi yüklenemedi (pystray yedeği kullanılacak): %s", exc)
            self._clr_ready = False
        return self._clr_ready

    def _acquire_slot(self) -> int:
        with self._lock:
            for idx in (0, 1):
                if idx not in self._active_slots:
                    self._active_slots[idx] = {"tag": "", "close": None}
                    return idx
            # 2 slot doluysa en üsttekini kapatıp slot 1'i yeniden kullan
            old = self._active_slots.pop(1, None)
            self._active_slots[1] = {"tag": "", "close": None}
        if old and callable(old.get("close")):
            try:
                old["close"]()
            except Exception:
                pass
        return 1

    def _release_slot(self, slot: int) -> None:
        with self._lock:
            self._active_slots.pop(slot, None)

    def dismiss_by_tag(self, tag: str) -> None:
        key = (tag or "").strip().lower()
        if not key:
            return
        closers: List[Callable[[], None]] = []
        with self._lock:
            for info in self._active_slots.values():
                if str(info.get("tag", "")).strip().lower() == key and callable(info.get("close")):
                    closers.append(info["close"])
        for fn in closers:
            try:
                fn()
            except Exception:
                pass

    def close_all(self) -> None:
        closers: List[Callable[[], None]] = []
        with self._lock:
            for info in self._active_slots.values():
                if callable(info.get("close")):
                    closers.append(info["close"])
            self._active_slots.clear()
        for fn in closers:
            try:
                fn()
            except Exception:
                pass

    def show(
        self,
        title: str,
        message: str,
        severity: str = "warn",
        metric_badge: str = "",
        action_hint: str = "open_app",
        alert_id: str = "",
        tag: str = "",
        duration_ms: int = 12000,
    ) -> bool:
        if not self._ensure_clr():
            return False
        try:
            import System  # type: ignore

            slot = self._acquire_slot()
            norm_tag = (tag or metric_badge or alert_id or "").strip().lower()

            def _sta_entry() -> None:
                try:
                    from System.Drawing import (  # type: ignore
                        Color,
                        Font,
                        FontStyle,
                        Icon,
                        Pen,
                        Point,
                        Rectangle,
                        Region,
                        Size,
                        SolidBrush,
                    )
                    from System.Drawing.Drawing2D import GraphicsPath, SmoothingMode  # type: ignore
                    from System.Windows.Forms import (  # type: ignore
                        Application,
                        ApplicationContext,
                        Button,
                        ContentAlignment,
                        Cursors,
                        FlatStyle,
                        Form,
                        FormBorderStyle,
                        FormStartPosition,
                        Label,
                        PictureBox,
                        PictureBoxSizeMode,
                        Screen,
                    )

                    w, h = 408, 138
                    sev = (severity or "warn").lower()
                    if sev == "critical":
                        accent = Color.FromArgb(239, 68, 68)
                        bg = Color.FromArgb(18, 10, 14)
                        badge_bg = Color.FromArgb(56, 20, 26)
                        badge_fg = Color.FromArgb(254, 202, 202)
                        btn_bg = Color.FromArgb(185, 28, 28)
                    elif sev == "info":
                        accent = Color.FromArgb(34, 197, 94)
                        bg = Color.FromArgb(9, 18, 14)
                        badge_bg = Color.FromArgb(16, 48, 32)
                        badge_fg = Color.FromArgb(187, 247, 208)
                        btn_bg = Color.FromArgb(22, 163, 74)
                    else:
                        accent = Color.FromArgb(245, 158, 11)
                        bg = Color.FromArgb(12, 16, 24)
                        badge_bg = Color.FromArgb(54, 38, 14)
                        badge_fg = Color.FromArgb(253, 230, 138)
                        btn_bg = Color.FromArgb(37, 99, 235)

                    if (action_hint or "").startswith("run_capsule:"):
                        btn_bg = Color.FromArgb(22, 163, 74)

                    form = Form()
                    form.FormBorderStyle = getattr(FormBorderStyle, "None")
                    form.StartPosition = FormStartPosition.Manual
                    form.ShowInTaskbar = False
                    form.TopMost = True
                    form.BackColor = bg
                    form.Size = Size(w, h)
                    form.Opacity = 0.0

                    wa = Screen.PrimaryScreen.WorkingArea
                    pos_x = max(12, wa.Right - w - 12)
                    pos_y = max(12, wa.Bottom - h - 12 - slot * (h + 10))
                    form.Location = Point(pos_x, pos_y)

                    # Yuvarlatılmış köşe bölgesi
                    radius = 14
                    path = GraphicsPath()
                    path.AddArc(0, 0, radius, radius, 180, 90)
                    path.AddArc(w - radius, 0, radius, radius, 270, 90)
                    path.AddArc(w - radius, h - radius, radius, radius, 0, 90)
                    path.AddArc(0, h - radius, radius, radius, 90, 90)
                    path.CloseFigure()
                    form.Region = Region(path)

                    def _on_paint(sender: Any, e: Any) -> None:
                        g = e.Graphics
                        g.SmoothingMode = SmoothingMode.AntiAlias
                        # Üst neon aksan şeridi
                        accent_brush = SolidBrush(accent)
                        g.FillRectangle(accent_brush, 0, 0, w, 3)
                        # Kenar çizgisi
                        border_pen = Pen(Color.FromArgb(175, accent.R, accent.G, accent.B), 1.5)
                        g.DrawPath(border_pen, path)
                        # Durum noktası
                        g.FillEllipse(accent_brush, 15, 17, 10, 10)
                        accent_brush.Dispose()
                        border_pen.Dispose()

                    form.Paint += _on_paint

                    # İkon (varsa) veya başlık hizası
                    title_x = 32
                    if self.ico_path.exists():
                        try:
                            pb = PictureBox()
                            pb.Size = Size(18, 18)
                            pb.Location = Point(31, 13)
                            pb.SizeMode = PictureBoxSizeMode.StretchImage
                            pb.BackColor = bg
                            pb.Image = Icon(str(self.ico_path)).ToBitmap()
                            form.Controls.Add(pb)
                            title_x = 55
                        except Exception:
                            pass

                    # Kapat butonu (✕)
                    btn_close = Button()
                    btn_close.Text = "✕"
                    btn_close.FlatStyle = FlatStyle.Flat
                    btn_close.FlatAppearance.BorderSize = 0
                    btn_close.FlatAppearance.MouseOverBackColor = Color.FromArgb(40, 255, 255, 255)
                    btn_close.BackColor = bg
                    btn_close.ForeColor = Color.FromArgb(170, 185, 195)
                    btn_close.Font = Font("Segoe UI", 9.0, FontStyle.Bold)
                    btn_close.Size = Size(26, 24)
                    btn_close.Location = Point(w - 34, 9)
                    btn_close.Cursor = Cursors.Hand
                    form.Controls.Add(btn_close)

                    # Süreç/Metrik rozeti (örn: cs2.exe)
                    title_max_w = w - title_x - 42
                    if metric_badge:
                        lbl_badge = Label()
                        lbl_badge.Text = f" {metric_badge[:20]} "
                        lbl_badge.BackColor = badge_bg
                        lbl_badge.ForeColor = badge_fg
                        lbl_badge.Font = Font("Segoe UI", 8.0, FontStyle.Bold)
                        lbl_badge.AutoSize = True
                        lbl_badge.Padding = System.Windows.Forms.Padding(4, 2, 4, 2)
                        form.Controls.Add(lbl_badge)
                        lbl_badge.PerformLayout()
                        bw = min(130, max(54, lbl_badge.PreferredWidth))
                        lbl_badge.AutoSize = False
                        lbl_badge.TextAlign = ContentAlignment.MiddleCenter
                        lbl_badge.Size = Size(bw, 20)
                        lbl_badge.Location = Point(w - 38 - bw, 11)
                        title_max_w = max(120, lbl_badge.Location.X - title_x - 6)

                    # Başlık
                    lbl_title = Label()
                    lbl_title.Text = (title or "Core Optimizer")[:46]
                    lbl_title.ForeColor = Color.FromArgb(245, 250, 248)
                    lbl_title.BackColor = bg
                    lbl_title.Font = Font("Segoe UI", 10.0, FontStyle.Bold)
                    lbl_title.Location = Point(title_x, 11)
                    lbl_title.Size = Size(title_max_w, 22)
                    lbl_title.AutoEllipsis = True
                    form.Controls.Add(lbl_title)

                    # Mesaj gövdesi
                    lbl_msg = Label()
                    lbl_msg.Text = (message or "")[:200]
                    lbl_msg.ForeColor = Color.FromArgb(204, 218, 214)
                    lbl_msg.BackColor = bg
                    lbl_msg.Font = Font("Segoe UI", 9.0)
                    lbl_msg.Location = Point(15, 38)
                    lbl_msg.Size = Size(w - 30, 50)
                    lbl_msg.AutoEllipsis = True
                    form.Controls.Add(lbl_msg)

                    # Alt zaman + kaynak etiketi
                    lbl_foot = Label()
                    lbl_foot.Text = f"{datetime.now().strftime('%H:%M:%S')} • Core Optimizer"
                    lbl_foot.ForeColor = Color.FromArgb(132, 152, 148)
                    lbl_foot.BackColor = bg
                    lbl_foot.Font = Font("Segoe UI", 8.0)
                    lbl_foot.Location = Point(15, h - 30)
                    lbl_foot.Size = Size(165, 20)
                    form.Controls.Add(lbl_foot)

                    closing_flag = {"done": False}
                    ctx = ApplicationContext()
                    fade_timer = System.Windows.Forms.Timer()
                    fade_timer.Interval = 24
                    life_timer = System.Windows.Forms.Timer()
                    life_timer.Interval = max(3500, int(duration_ms))

                    def _do_close(invoke_dismiss: bool = False) -> None:
                        if closing_flag["done"]:
                            return
                        closing_flag["done"] = True
                        try:
                            fade_timer.Stop()
                            life_timer.Stop()
                        except Exception:
                            pass
                        if invoke_dismiss and alert_id and self._on_dismiss is not None:
                            try:
                                self._on_dismiss(alert_id)
                            except Exception:
                                pass
                        try:
                            form.Close()
                            form.Dispose()
                        except Exception:
                            pass
                        try:
                            ctx.ExitThread()
                        except Exception:
                            pass

                    def _safe_remote_close() -> None:
                        try:
                            if not form.IsDisposed and form.IsHandleCreated:
                                form.BeginInvoke(System.Action(lambda: _do_close(False)))
                        except Exception:
                            pass

                    with self._lock:
                        if slot in self._active_slots:
                            self._active_slots[slot] = {"tag": norm_tag, "close": _safe_remote_close}

                    # Alt etkileşim butonları
                    btn_sec = Button()
                    btn_sec.Text = L("Anladım", "Dismiss")
                    btn_sec.FlatStyle = FlatStyle.Flat
                    btn_sec.FlatAppearance.BorderSize = 1
                    btn_sec.FlatAppearance.BorderColor = Color.FromArgb(60, 82, 78)
                    btn_sec.FlatAppearance.MouseOverBackColor = Color.FromArgb(34, 46, 44)
                    btn_sec.BackColor = Color.FromArgb(22, 30, 34)
                    btn_sec.ForeColor = Color.FromArgb(215, 226, 224)
                    btn_sec.Font = Font("Segoe UI", 8.5, FontStyle.Bold)
                    btn_sec.Size = Size(72, 28)
                    btn_sec.Location = Point(w - 86, h - 38)
                    btn_sec.Cursor = Cursors.Hand
                    btn_sec.Click += lambda s, e: _do_close(True)
                    form.Controls.Add(btn_sec)

                    if action_hint and action_hint != "none":
                        btn_pri = Button()
                        if action_hint.startswith("run_capsule:"):
                            btn_pri.Text = L("✦ Kapsülü Başlat", "✦ Start Capsule")
                            pri_w = 128
                        else:
                            btn_pri.Text = L("Uygulamayı Aç", "Open App")
                            pri_w = 112
                        btn_pri.FlatStyle = FlatStyle.Flat
                        btn_pri.FlatAppearance.BorderSize = 0
                        btn_pri.BackColor = btn_bg
                        btn_pri.ForeColor = Color.White
                        btn_pri.Font = Font("Segoe UI", 8.5, FontStyle.Bold)
                        btn_pri.Size = Size(pri_w, 28)
                        btn_pri.Location = Point(btn_sec.Location.X - pri_w - 8, h - 38)
                        btn_pri.Cursor = Cursors.Hand

                        def _on_primary(s: Any, e: Any) -> None:
                            cb = self._on_action
                            _do_close(False)
                            if cb is not None:
                                threading.Thread(
                                    target=cb,
                                    args=(action_hint, alert_id, metric_badge),
                                    daemon=True,
                                ).start()

                        btn_pri.Click += _on_primary
                        form.Controls.Add(btn_pri)

                    btn_close.Click += lambda s, e: _do_close(True)

                    # Fare üzerindeyken kapanmayı beklet
                    hover_state = {"over": False}

                    def _enter(s: Any, e: Any) -> None:
                        hover_state["over"] = True

                    def _leave(s: Any, e: Any) -> None:
                        hover_state["over"] = False

                    form.MouseEnter += _enter
                    form.MouseLeave += _leave
                    lbl_msg.MouseEnter += _enter
                    lbl_title.MouseEnter += _enter

                    def _on_fade(s: Any, e: Any) -> None:
                        if closing_flag["done"]:
                            fade_timer.Stop()
                            return
                        nxt = min(0.97, float(form.Opacity) + 0.14)
                        form.Opacity = nxt
                        if nxt >= 0.96:
                            fade_timer.Stop()

                    def _on_life(s: Any, e: Any) -> None:
                        if hover_state["over"]:
                            life_timer.Interval = 3000
                            return
                        _do_close(False)

                    fade_timer.Tick += _on_fade
                    life_timer.Tick += _on_life

                    # WS_EX_NOACTIVATE (0x08000000) | WS_EX_TOOLWINDOW (0x00000080) | WS_EX_TOPMOST (0x00000008)
                    hwnd = form.Handle.ToInt64()
                    user32 = ctypes.windll.user32
                    GWL_EXSTYLE = -20
                    ex = user32.GetWindowLongW(hwnd, GWL_EXSTYLE)
                    user32.SetWindowLongW(hwnd, GWL_EXSTYLE, ex | 0x08000000 | 0x00000080 | 0x00000008)
                    # SW_SHOWNOACTIVATE = 4, HWND_TOPMOST = -1
                    user32.ShowWindow(hwnd, 4)
                    user32.SetWindowPos(hwnd, -1, pos_x, pos_y, w, h, 0x0010 | 0x0040)

                    fade_timer.Start()
                    life_timer.Start()
                    Application.Run(ctx)
                except Exception as exc:
                    _APP_LOG.debug("Masaüstü tepsi bildirimi oluşturulamadı: %s", exc)
                finally:
                    self._release_slot(slot)

            st = System.Threading.Thread(System.Threading.ThreadStart(_sta_entry))
            st.SetApartmentState(System.Threading.ApartmentState.STA)
            st.IsBackground = True
            st.Start()
            return True
        except Exception as exc:
            _APP_LOG.debug("Masaüstü tepsi bildirim iş parçacığı başlatılamadı: %s", exc)
            return False


class TrayController:
    """Windows Gizli Simgeler (System Tray) denetleyicisi: küçültülünce tepsiye iner, sağ alt bildirimleri basar."""

    def __init__(self, state: CoreOptimizerState, ico_path: Path, app_title: str = "Core Optimizer") -> None:
        self.state = state
        self.ico_path = ico_path
        self.app_title = app_title
        self.window: Any = None
        self.icon: Any = None
        self._thread: Optional[threading.Thread] = None
        self._first_minimize_notified = False
        self._skip_next_hide_until: float = 0.0
        self.quitting = False
        self.toast_manager = DesktopTrayToastManager(
            ico_path=ico_path,
            on_action=self._handle_toast_action,
            on_dismiss=self._handle_toast_dismiss,
        )

    def _handle_toast_action(self, action_hint: str, alert_id: str, trigger_app: str) -> None:
        if action_hint.startswith("run_capsule:"):
            cid = action_hint[len("run_capsule:") :].strip()
            if cid:
                self.state.run_capsule_from_tray(cid, trigger_app=trigger_app, alert_id=alert_id)
                return
        if alert_id:
            self.state.dismiss_anomaly(alert_id)
        self.show_window()

    def _handle_toast_dismiss(self, alert_id: str) -> None:
        if alert_id:
            self.state.dismiss_anomaly(alert_id)

    def dismiss_toast_tag(self, tag: str) -> None:
        self.toast_manager.dismiss_by_tag(tag)

    def _load_icon_image(self) -> Any:
        if Image is None:
            return None
        try:
            if self.ico_path.exists():
                return Image.open(str(self.ico_path)).convert("RGBA")
        except Exception:
            pass
        # Yedek neon küre simgesi
        img = Image.new("RGBA", (64, 64), (4, 7, 18, 255))
        draw = ImageDraw.Draw(img)
        draw.ellipse((6, 6, 58, 58), fill=(14, 30, 68, 255), outline=(34, 211, 238, 255), width=4)
        draw.ellipse((20, 20, 44, 44), fill=(139, 92, 246, 255))
        return img

    def _build_menu(self) -> Any:
        if pystray is None:
            return None
        return pystray.Menu(
            pystray.MenuItem(
                lambda _: L("Core Optimizer'ı Göster", "Show Core Optimizer"),
                lambda icon, item: self.show_window(),
                default=True,
            ),
            pystray.MenuItem(
                lambda _: L("Hızlı Bakım Tara", "Quick Health Scan"),
                lambda icon, item: self._scan_from_tray(),
            ),
            pystray.MenuItem(
                lambda _: L("Canlı Anomali Koruması", "Live Anomaly Guard"),
                lambda icon, item: self._toggle_guard(),
                checked=lambda item: self.state.guard_enabled,
            ),
            pystray.MenuItem(
                lambda _: L("Test Uyarısı Gönder (Sağ Alt)", "Send Test Alert (Bottom-Right)"),
                lambda icon, item: self._send_test_alert(),
            ),
            pystray.Menu.SEPARATOR,
            pystray.MenuItem(
                lambda _: L("Çıkış", "Exit"),
                lambda icon, item: self.exit_app(),
            ),
        )

    def start(self) -> bool:
        if pystray is None or Image is None:
            return False
        try:
            img = self._load_icon_image()
            self.icon = pystray.Icon(
                "CoreOptimizer",
                img,
                "Core Optimizer — Canlı Koruma",
                menu=self._build_menu(),
            )
            self.state.tray_notifier = self.notify
            self.state.tray_controller = self
            self._thread = threading.Thread(target=self.icon.run, name="CoreOptimizerTray", daemon=True)
            self._thread.start()
            return True
        except Exception:
            return False

    def refresh_menu(self) -> None:
        try:
            if self.icon is not None:
                self.icon.update_menu()
        except Exception:
            pass

    def notify(
        self,
        title: str,
        message: str,
        severity: str = "info",
        metric_badge: str = "",
        action_hint: str = "none",
        alert_id: str = "",
        tag: str = "",
        duration_ms: int = 8000,
    ) -> bool:
        """Windows sağ alt Gizli Simgeler (System Tray) üzerinde anlık pop-up bildirim gösterir."""
        clean_title = (title or "Core Optimizer")[:60]
        clean_msg = (message or "")[:240]
        shown = self.toast_manager.show(
            title=clean_title,
            message=clean_msg,
            severity=severity,
            metric_badge=metric_badge,
            action_hint=action_hint,
            alert_id=alert_id,
            tag=tag,
            duration_ms=duration_ms,
        )
        if shown:
            return True
        if self.icon is None:
            return False
        try:
            self.icon.notify(clean_msg, clean_title)
            return True
        except Exception:
            return False

    def notify_alert(self, alert: Dict[str, Any]) -> bool:
        """Anomali veya otomatik kapsül uyarısını etkileşimli sağ alt masaüstü tepsi bildirimi olarak basar."""
        kind = str(alert.get("kind", ""))
        badge = str(alert.get("metric_badge", ""))
        return self.notify(
            title=str(alert.get("title", "Core Optimizer")),
            message=str(alert.get("message", "")),
            severity=str(alert.get("severity", "warn")),
            metric_badge=badge,
            action_hint=str(alert.get("action_hint", "open_app")),
            alert_id=str(alert.get("alert_id", "")),
            tag=badge if kind == "auto_capsule_suggest" else str(alert.get("alert_id", "")),
            duration_ms=13000 if kind == "auto_capsule_suggest" else 10000,
        )

    def minimize_window(self) -> None:
        """Pencereyi görev çubuğunda simge durumuna küçültür (tepsiye gizlemeden)."""
        self._skip_next_hide_until = time.monotonic() + 1.2
        win = self.window

        def _do_min() -> None:
            if win is not None:
                try:
                    win.minimize()
                    return
                except Exception:
                    pass
            if sys.platform.startswith("win"):
                try:
                    user32 = ctypes.windll.user32
                    hwnd = user32.FindWindowW(None, self.app_title)
                    if hwnd:
                        user32.ShowWindow(hwnd, 6)  # SW_MINIMIZE
                except Exception:
                    pass

        threading.Timer(0.03, _do_min).start()

    def hide_to_tray(self) -> None:
        """Pencereyi görev çubuğundan gizleyip Gizli Simgeler bölümünde çalışmaya devam ettirir."""
        win = self.window
        if win is None:
            return

        def _do_hide() -> None:
            try:
                win.hide()
            except Exception:
                pass
            if not self._first_minimize_notified:
                self._first_minimize_notified = True
                self.notify(
                    L("Core Optimizer — Gizli Simgelerde", "Core Optimizer — In System Tray"),
                    L(
                        "Program arka planda çalışmaya devam ediyor. Ani kasma, ısı veya voltaj/güç dalgalanmasında sağ altta uyarılacaksın.",
                        "Running in the background. You will get instant bottom-right alerts on lag, heat, or voltage/power anomalies.",
                    ),
                )

        threading.Timer(0.06, _do_hide).start()

    def show_window(self) -> None:
        """Gizli Simgelerden pencereyi geri açar ve öne getirir."""
        win = self.window
        if win is not None:
            try:
                win.show()
                win.restore()
            except Exception:
                pass
        if sys.platform.startswith("win"):
            try:
                user32 = ctypes.windll.user32
                hwnd = user32.FindWindowW(None, self.app_title)
                if hwnd:
                    user32.ShowWindow(hwnd, 5)  # SW_SHOW
                    user32.ShowWindow(hwnd, 9)  # SW_RESTORE
                    user32.SetForegroundWindow(hwnd)
            except Exception:
                pass

    def _scan_from_tray(self) -> None:
        self.state.start_scan()
        self.notify(
            "Core Optimizer",
            L("Arka planda hızlı sistem taraması başlatıldı.", "Quick background system scan started."),
        )

    def _toggle_guard(self) -> None:
        self.state.guard_enabled = not self.state.guard_enabled
        threading.Thread(
            target=save_settings,
            args=({"anomaly_guard_enabled": self.state.guard_enabled},),
            daemon=True,
        ).start()
        self.refresh_menu()
        self.notify(
            "Core Optimizer",
            L("Canlı Anomali Koruması AÇILDI.", "Live Anomaly Guard ENABLED.")
            if self.state.guard_enabled
            else L("Canlı Anomali Koruması duraklatıldı.", "Live Anomaly Guard paused."),
        )

    def _send_test_alert(self) -> None:
        if self.state.watchdog is not None:
            self.state.watchdog.trigger_test_alert()

    def exit_app(self) -> None:
        self.quitting = True
        self.state.shutdown_requested = True
        if self.state.watchdog is not None:
            self.state.watchdog.stop()
        try:
            if self.window is not None:
                self.window.destroy()
        except Exception:
            pass
        self.stop()

    def stop(self) -> None:
        try:
            self.toast_manager.close_all()
        except Exception:
            pass
        try:
            if self.icon is not None:
                self.icon.stop()
        except Exception:
            pass


def _find_chromium_browser() -> Optional[str]:
    candidates = [
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files\BraveSoftware\Brave-Browser\Application\brave.exe",
    ]
    for p in candidates:
        if os.path.exists(p):
            return p
    if sys.platform.startswith("win"):
        import winreg

        for exe in ("msedge.exe", "chrome.exe", "brave.exe"):
            for hive in (winreg.HKEY_LOCAL_MACHINE, winreg.HKEY_CURRENT_USER):
                try:
                    with winreg.OpenKey(hive, rf"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\{exe}") as k:
                        val, _ = winreg.QueryValueEx(k, "")
                        if val and os.path.exists(val):
                            return val
                except OSError:
                    pass
    return shutil.which("msedge") or shutil.which("chrome")


def _apply_dark_titlebar_and_icon(title: str, ico_path: Path) -> None:
    """Windows 10/11 pencere başlığını koyu temaya geçirir ve CoreOptimizer.ico simgesini atar."""
    if not sys.platform.startswith("win"):
        return
    try:
        user32 = ctypes.windll.user32
        dwmapi = ctypes.windll.dwmapi
        hwnd = 0
        for _ in range(40):
            hwnd = user32.FindWindowW(None, title)
            if hwnd:
                break
            time.sleep(0.1)
        if not hwnd:
            return
        # Koyu Windows başlık çubuğu (DWMWA_USE_IMMERSIVE_DARK_MODE = 20 / 19)
        dark_val = ctypes.c_int(1)
        for attr in (20, 19):
            try:
                dwmapi.DwmSetWindowAttribute(hwnd, attr, ctypes.byref(dark_val), ctypes.sizeof(dark_val))
            except Exception:
                pass
        # Özel .ico pencere simgesi
        if ico_path.exists():
            IMAGE_ICON = 1
            LR_LOADFROMFILE = 0x0010
            WM_SETICON = 0x0080
            hicon_big = user32.LoadImageW(0, str(ico_path), IMAGE_ICON, 32, 32, LR_LOADFROMFILE)
            hicon_sm = user32.LoadImageW(0, str(ico_path), IMAGE_ICON, 16, 16, LR_LOADFROMFILE)
            if hicon_big:
                user32.SendMessageW(hwnd, WM_SETICON, 1, hicon_big)
            if hicon_sm:
                user32.SendMessageW(hwnd, WM_SETICON, 0, hicon_sm)
    except Exception:
        pass


_INSTANCE_MUTEX_HANDLE: Optional[int] = None


def _acquire_single_instance(title: str = "Core Optimizer") -> bool:
    global _INSTANCE_MUTEX_HANDLE
    if not sys.platform.startswith("win"):
        return True
    try:
        kernel32 = ctypes.windll.kernel32
        user32 = ctypes.windll.user32
        mutex = kernel32.CreateMutexW(None, True, "Global\\CoreOptimizer_NativeWebView_Mutex")
        if kernel32.GetLastError() == 183:
            hwnd = user32.FindWindowW(None, title)
            if hwnd:
                user32.ShowWindow(hwnd, 5)  # SW_SHOW (gizli simgelerden çıkar)
                user32.ShowWindow(hwnd, 9)  # SW_RESTORE
                user32.SetForegroundWindow(hwnd)
            if mutex:
                kernel32.CloseHandle(mutex)
            return False
        _INSTANCE_MUTEX_HANDLE = mutex
        return True
    except Exception:
        return True


def main() -> None:
    app_title = "Core Optimizer"
    if not _acquire_single_instance(app_title):
        return

    ico_path = _resource_path("CoreOptimizer.ico")
    if sys.platform.startswith("win"):
        _register_windows_aumid("CoreOptimizer.CosmicApp", app_title, ico_path)
        try:
            ctypes.windll.shell32.SetCurrentProcessExplicitAppUserModelID("CoreOptimizer.CosmicApp")
        except Exception:
            pass

    token = secrets.token_urlsafe(24)
    state = CoreOptimizerState()
    server = create_server(state, token)
    port = server.server_address[1]
    url = f"http://127.0.0.1:{port}/?token={token}"

    srv_thread = threading.Thread(target=server.serve_forever, daemon=True)
    srv_thread.start()

    # İlk açılışta arka plan taramasını başlat
    state.start_scan()

    storage_dir = Path(os.environ.get("LOCALAPPDATA", str(Path.home()))) / "CoreOptimizer" / "WebView2Data"
    storage_dir.mkdir(parents=True, exist_ok=True)

    # Gizli Simgeler (System Tray) + Arka Plan Canlı Anomali Bekçisi + Akıllı Otomatik Kapsül İzleyici
    tray = TrayController(state, ico_path, app_title=app_title)
    tray_ready = tray.start()
    watchdog = SystemAnomalyWatchdog(state)
    state.watchdog = watchdog
    watchdog.start()
    if state.auto_capsule_watcher is not None:
        state.auto_capsule_watcher.start()

    try:
        import webview

        # Tarayıcı açmadan doğrudan gömülü yerel Windows WebView2 masaüstü penceresi!
        win = webview.create_window(
            title=app_title,
            url=url,
            width=1320,
            height=860,
            min_size=(960, 620),
            background_color="#040712",
            text_select=False,
        )
        tray.window = win
        if tray_ready:
            def _on_minimized() -> None:
                if not tray.quitting and time.monotonic() >= tray._skip_next_hide_until:
                    tray.hide_to_tray()

            win.events.minimized += _on_minimized

        def _on_closing() -> bool:
            # Tepsi menüsünden veya çıkış onay modalından 'Evet, Kapat' seçildiyse hemen kapat
            if tray.quitting or state.shutdown_requested:
                return True

            def _prompt_exit_confirm() -> None:
                try:
                    handled = win.evaluate_js("Boolean(window.__openExitConfirm && window.__openExitConfirm())")
                    if handled:
                        return
                except Exception:
                    pass
                # WebView2 henüz yüklenmediyse güvenli yerel Windows onay kutusu yedeği
                try:
                    if sys.platform.startswith("win"):
                        res = ctypes.windll.user32.MessageBoxW(
                            0,
                            L(
                                "Core Optimizer'ı kapatmak istediğinize emin misiniz?\n\nArka plandaki Canlı Koruma ve Otomatik Kapsül İzleyici durdurulacaktır.",
                                "Are you sure you want to exit Core Optimizer?\n\nLive Anomaly Guard and Auto-Capsule monitoring will stop.",
                            ),
                            app_title,
                            0x00000004 | 0x00000020 | 0x00000100,  # MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2
                        )
                        if res == 6:  # IDYES
                            tray.exit_app()
                        return
                except Exception:
                    pass
                tray.exit_app()

            threading.Timer(0.02, _prompt_exit_confirm).start()
            return False

        win.events.closing += _on_closing

        threading.Thread(target=_apply_dark_titlebar_and_icon, args=(app_title, ico_path), daemon=True).start()
        webview.start(
            gui="edgechromium",
            private_mode=False,
            storage_path=str(storage_dir),
            icon=str(ico_path) if ico_path.exists() else None,
        )
    except Exception:
        # WebView2 bulunamayan nadir sistemler için yedek sessiz uygulama penceresi
        browser = _find_chromium_browser()
        if browser:
            subprocess.Popen(
                [
                    browser,
                    f"--app={url}",
                    "--guest",
                    "--no-first-run",
                    "--no-default-browser-check",
                    "--disable-sync",
                    "--window-size=1320,860",
                ]
            )
            start_ts = time.monotonic()
            while not state.shutdown_requested:
                time.sleep(0.6)
                if (time.monotonic() - start_ts) > 15.0 and (time.monotonic() - state.last_heartbeat) > 10.0:
                    break
        else:
            webbrowser.open(url)
    finally:
        if state.auto_capsule_watcher is not None:
            state.auto_capsule_watcher.stop()
        watchdog.stop()
        tray.stop()
        try:
            server.shutdown()
            server.server_close()
        except Exception:
            pass


if __name__ == "__main__":
    main()
