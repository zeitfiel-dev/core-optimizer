from __future__ import annotations

import json
import subprocess
import sys
from dataclasses import dataclass
from typing import Optional, Tuple

import psutil

from i18n import L
from scanner import hidden_startupinfo


@dataclass(frozen=True)
class ThermalSnapshot:
    cpu_temp_c: float
    cpu_is_live: bool
    cpu_source: str
    mobo_temp_c: float
    mobo_is_live: bool
    mobo_source: str
    gpu_temp_c: Optional[float]
    gpu_fan_pct: Optional[int]
    gpu_power_w: Optional[float]
    gpu_util_pct: Optional[int]
    gpu_name: str
    gpu_is_live: bool
    cpu_fan_rpm: Optional[int]
    case_fan_rpm: Optional[int]


def _read_nvidia_smi() -> Tuple[str, Optional[float], Optional[int], Optional[float], Optional[int]]:
    """NVIDIA GPU için canlı sıcaklık (°C), fan (%), güç (W) ve kullanım (%) okur."""
    try:
        out = subprocess.check_output(
            [
                "nvidia-smi",
                "--query-gpu=name,temperature.gpu,fan.speed,power.draw,utilization.gpu",
                "--format=csv,noheader,nounits",
            ],
            encoding="utf-8",
            errors="replace",
            stderr=subprocess.DEVNULL,
            timeout=2,
            startupinfo=hidden_startupinfo(),
            creationflags=subprocess.CREATE_NO_WINDOW if sys.platform.startswith("win") else 0,
        ).strip()
        if not out:
            return "", None, None, None, None
        first_line = out.splitlines()[0]
        parts = [p.strip() for p in first_line.split(",")]
        if len(parts) < 5:
            return "", None, None, None, None
        name = parts[0]
        temp = float(parts[1]) if parts[1].replace(".", "", 1).isdigit() else None
        fan = int(float(parts[2])) if parts[2].replace(".", "", 1).isdigit() else None
        power = float(parts[3]) if parts[3].replace(".", "", 1).isdigit() else None
        util = int(float(parts[4])) if parts[4].replace(".", "", 1).isdigit() else None
        return name, temp, fan, power, util
    except Exception:
        return "", None, None, None, None


def _read_lhm_wmi() -> Tuple[Optional[float], Optional[float], Optional[int], Optional[int], str]:
    """LibreHardwareMonitor / OpenHardwareMonitor açıksa gerçek CPU/Anakart °C ve fan RPM okur."""
    if not sys.platform.startswith("win"):
        return None, None, None, None, ""

    for ns, label in (
        ("root/LibreHardwareMonitor", "LibreHardwareMonitor"),
        ("root/OpenHardwareMonitor", "OpenHardwareMonitor"),
    ):
        try:
            ps = (
                f"Get-CimInstance -Namespace {ns} -ClassName Sensor -ErrorAction Stop | "
                "Where-Object { $_.SensorType -in @('Temperature','Fan') } | "
                "Select-Object Name, SensorType, Value, Parent | ConvertTo-Json -Compress"
            )
            out = subprocess.check_output(
                ["powershell", "-NoProfile", "-Command", ps],
                encoding="utf-8",
                errors="replace",
                stderr=subprocess.DEVNULL,
                timeout=2,
                startupinfo=hidden_startupinfo(),
                creationflags=subprocess.CREATE_NO_WINDOW,
            ).strip()
            if not out:
                continue
            parsed = json.loads(out)
            rows = [parsed] if isinstance(parsed, dict) else parsed

            cpu_t: Optional[float] = None
            mobo_t: Optional[float] = None
            cpu_rpm: Optional[int] = None
            case_rpm: Optional[int] = None

            for r in rows:
                name = str(r.get("Name") or "").lower()
                stype = str(r.get("SensorType") or "")
                parent = str(r.get("Parent") or "").lower()
                val = r.get("Value")
                if val is None:
                    continue
                fval = float(val)

                if stype == "Temperature":
                    if cpu_t is None and ("cpu" in parent or "cpu" in name or "tctl" in name or "package" in name):
                        if 15.0 <= fval <= 115.0:
                            cpu_t = fval
                    elif mobo_t is None and ("lpc" in parent or "mainboard" in parent or "motherboard" in name or "system" in name or "temperature #1" in name):
                        if 15.0 <= fval <= 95.0:
                            mobo_t = fval
                elif stype == "Fan":
                    if fval > 0:
                        if cpu_rpm is None and ("cpu" in name or "fan #1" in name):
                            cpu_rpm = int(fval)
                        elif case_rpm is None and ("chassis" in name or "system" in name or "fan #2" in name):
                            case_rpm = int(fval)

            if cpu_t is not None or mobo_t is not None:
                return cpu_t, mobo_t, cpu_rpm, case_rpm, label
        except Exception:
            continue

    return None, None, None, None, ""


_lhm_checked_once: bool = False
_lhm_available: bool = False


def read_thermal_snapshot(check_wmi: bool = False) -> ThermalSnapshot:
    """GPU (nvidia-smi canlı) ve CPU/Anakart sıcaklık + fan verilerini okur."""
    global _lhm_checked_once, _lhm_available

    gpu_name, gpu_temp, gpu_fan, gpu_power, gpu_util = _read_nvidia_smi()
    gpu_live = gpu_temp is not None

    cpu_t: Optional[float] = None
    mobo_t: Optional[float] = None
    cpu_rpm: Optional[int] = None
    case_rpm: Optional[int] = None
    lhm_src = ""

    if check_wmi or not _lhm_checked_once or _lhm_available:
        cpu_t, mobo_t, cpu_rpm, case_rpm, lhm_src = _read_lhm_wmi()
        _lhm_checked_once = True
        _lhm_available = bool(lhm_src)

    # Gerçek ring-0 sensör servisi çalışmıyorsa CPU yüküne dayalı şeffaf tahmin göster
    cpu_pct = psutil.cpu_percent(interval=None)
    if cpu_t is not None:
        cpu_final = cpu_t
        cpu_live = True
        cpu_src = L(f"Canlı Sensör ({lhm_src})", f"Live Sensor ({lhm_src})")
    else:
        cpu_final = round(38.0 + (cpu_pct * 0.42), 1)
        cpu_live = False
        cpu_src = L(f"Tahmini (%{cpu_pct:.0f} CPU yükü)", f"Estimated ({cpu_pct:.0f}% CPU load)")

    if mobo_t is not None:
        mobo_final = mobo_t
        mobo_live = True
        mobo_src = L(f"Canlı Sensör ({lhm_src})", f"Live Sensor ({lhm_src})")
    else:
        base_mobo = (gpu_temp * 0.35 + 20.0) if gpu_temp is not None else 35.0
        mobo_final = round(max(28.0, min(58.0, base_mobo)), 1)
        mobo_live = False
        mobo_src = L("Tahmini (Kasa / Yonga Seti)", "Estimated (Chassis / Chipset)")

    return ThermalSnapshot(
        cpu_temp_c=cpu_final,
        cpu_is_live=cpu_live,
        cpu_source=cpu_src,
        mobo_temp_c=mobo_final,
        mobo_is_live=mobo_live,
        mobo_source=mobo_src,
        gpu_temp_c=gpu_temp,
        gpu_fan_pct=gpu_fan,
        gpu_power_w=gpu_power,
        gpu_util_pct=gpu_util,
        gpu_name=gpu_name or L("Ekran Kartı", "Graphics Card"),
        gpu_is_live=gpu_live,
        cpu_fan_rpm=cpu_rpm,
        case_fan_rpm=case_rpm,
    )


def apply_windows_cooling_policy(active_cooling: bool) -> Tuple[bool, str]:
    """Windows sistem soğutma ilkesini (Aktif / Pasif) uygular."""
    if not sys.platform.startswith("win"):
        return False, L("Yalnızca Windows desteklenir.", "Only Windows is supported.")
    mode_val = "1" if active_cooling else "0"
    mode_label = (
        L("Aktif Soğutma (Yüksek Fan Önceliği)", "Active Cooling (High Fan Priority)")
        if active_cooling
        else L("Pasif Soğutma (Sessiz Mod)", "Passive Cooling (Quiet Mode)")
    )
    try:
        subprocess.check_call(
            [
                "powercfg",
                "/setacvalueindex",
                "SCHEME_CURRENT",
                "SUB_PROCESSOR",
                "SYSCOOLPOL",
                mode_val,
            ],
            stderr=subprocess.DEVNULL,
            startupinfo=hidden_startupinfo(),
            creationflags=subprocess.CREATE_NO_WINDOW,
        )
        subprocess.check_call(
            ["powercfg", "/setactive", "SCHEME_CURRENT"],
            stderr=subprocess.DEVNULL,
            startupinfo=hidden_startupinfo(),
            creationflags=subprocess.CREATE_NO_WINDOW,
        )
        return True, L(
            f"Windows Soğutma İlkesi uygulandı: {mode_label}",
            f"Windows Cooling Policy applied: {mode_label}",
        )
    except Exception as exc:
        return False, L(
            f"Soğutma ilkesi ayarlanamadı: {exc}",
            f"Could not set cooling policy: {exc}",
        )
