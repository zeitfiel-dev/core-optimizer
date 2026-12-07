use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sysinfo::System;

use crate::i18n::{tr_en, tr_en_string};
use crate::win_helpers::run_hidden_output;

static LHM_CHECKED_ONCE: AtomicBool = AtomicBool::new(false);
static LHM_AVAILABLE: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThermalSnapshot {
    pub cpu_temp_c: f64,
    pub cpu_is_live: bool,
    pub cpu_source: String,
    pub mobo_temp_c: f64,
    pub mobo_is_live: bool,
    pub mobo_source: String,
    pub gpu_temp_c: Option<f64>,
    pub gpu_fan_pct: Option<i64>,
    pub gpu_power_w: Option<f64>,
    pub gpu_util_pct: Option<i64>,
    pub gpu_name: String,
    pub gpu_is_live: bool,
    pub cpu_fan_rpm: Option<i64>,
    pub case_fan_rpm: Option<i64>,
}

fn read_nvidia_smi() -> (String, Option<f64>, Option<i64>, Option<f64>, Option<i64>) {
    let (ok, out, _) = run_hidden_output(
        &[
            "nvidia-smi",
            "--query-gpu=name,temperature.gpu,fan.speed,power.draw,utilization.gpu",
            "--format=csv,noheader,nounits",
        ],
        2.0,
    );
    if !ok || out.is_empty() {
        return (String::new(), None, None, None, None);
    }
    let Some(first_line) = out.lines().next() else {
        return (String::new(), None, None, None, None);
    };
    let parts: Vec<&str> = first_line.split(',').map(str::trim).collect();
    if parts.len() < 5 {
        return (String::new(), None, None, None, None);
    }
    let name = parts[0].to_string();
    let temp = parts[1].parse::<f64>().ok();
    let fan = parts[2].parse::<f64>().ok().map(|v| v as i64);
    let power = parts[3].parse::<f64>().ok();
    let util = parts[4].parse::<f64>().ok().map(|v| v as i64);
    (name, temp, fan, power, util)
}

fn read_lhm_wmi() -> (Option<f64>, Option<f64>, Option<i64>, Option<i64>, String) {
    if !cfg!(windows) {
        return (None, None, None, None, String::new());
    }
    for (ns, label) in [
        ("root/LibreHardwareMonitor", "LibreHardwareMonitor"),
        ("root/OpenHardwareMonitor", "OpenHardwareMonitor"),
    ] {
        let ps = format!(
            "Get-CimInstance -Namespace {ns} -ClassName Sensor -ErrorAction Stop | \
             Where-Object {{ $_.SensorType -in @('Temperature','Fan') }} | \
             Select-Object Name, SensorType, Value, Parent | ConvertTo-Json -Compress"
        );
        let (ok, out, _) = run_hidden_output(&["powershell", "-NoProfile", "-Command", &ps], 2.0);
        if !ok || out.is_empty() {
            continue;
        }
        let Ok(parsed) = serde_json::from_str::<Value>(&out) else {
            continue;
        };
        let rows: Vec<Value> = match parsed {
            Value::Array(arr) => arr,
            obj @ Value::Object(_) => vec![obj],
            _ => continue,
        };

        let mut cpu_t = None;
        let mut mobo_t = None;
        let mut cpu_rpm = None;
        let mut case_rpm = None;

        for r in rows {
            let name = r
                .get("Name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_lowercase();
            let stype = r.get("SensorType").and_then(Value::as_str).unwrap_or("");
            let parent = r
                .get("Parent")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_lowercase();
            let Some(fval) = r.get("Value").and_then(Value::as_f64) else {
                continue;
            };
            if stype == "Temperature" {
                if cpu_t.is_none()
                    && (parent.contains("cpu")
                        || name.contains("cpu")
                        || name.contains("tctl")
                        || name.contains("package"))
                    && (15.0..=115.0).contains(&fval)
                {
                    cpu_t = Some(fval);
                } else if mobo_t.is_none()
                    && (parent.contains("lpc")
                        || parent.contains("mainboard")
                        || name.contains("motherboard")
                        || name.contains("system")
                        || name.contains("temperature #1"))
                    && (15.0..=95.0).contains(&fval)
                {
                    mobo_t = Some(fval);
                }
            } else if stype == "Fan" && fval > 0.0 {
                if cpu_rpm.is_none() && (name.contains("cpu") || name.contains("fan #1")) {
                    cpu_rpm = Some(fval as i64);
                } else if case_rpm.is_none()
                    && (name.contains("chassis")
                        || name.contains("system")
                        || name.contains("fan #2"))
                {
                    case_rpm = Some(fval as i64);
                }
            }
        }
        if cpu_t.is_some() || mobo_t.is_some() {
            return (cpu_t, mobo_t, cpu_rpm, case_rpm, label.to_string());
        }
    }
    (None, None, None, None, String::new())
}

pub fn read_thermal_snapshot(check_wmi: bool) -> ThermalSnapshot {
    let (gpu_name, gpu_temp, gpu_fan, gpu_power, gpu_util) = read_nvidia_smi();
    let gpu_live = gpu_temp.is_some();

    let (mut cpu_t, mut mobo_t, mut cpu_rpm, mut case_rpm, mut lhm_src) =
        (None, None, None, None, String::new());
    if check_wmi
        || !LHM_CHECKED_ONCE.load(Ordering::Relaxed)
        || LHM_AVAILABLE.load(Ordering::Relaxed)
    {
        let res = read_lhm_wmi();
        cpu_t = res.0;
        mobo_t = res.1;
        cpu_rpm = res.2;
        case_rpm = res.3;
        lhm_src = res.4;
        LHM_CHECKED_ONCE.store(true, Ordering::Relaxed);
        LHM_AVAILABLE.store(!lhm_src.is_empty(), Ordering::Relaxed);
    }

    let mut sys = System::new();
    sys.refresh_cpu_usage();
    let cpu_pct = sys.global_cpu_usage() as f64;

    let (cpu_final, cpu_live, cpu_source) = if let Some(t) = cpu_t {
        (
            t,
            true,
            tr_en_string(
                format!("Canlı Sensör ({lhm_src})"),
                format!("Live Sensor ({lhm_src})"),
            ),
        )
    } else {
        let est = ((38.0 + cpu_pct * 0.42) * 10.0).round() / 10.0;
        (
            est,
            false,
            tr_en_string(
                format!("Tahmini (%{cpu_pct:.0} CPU yükü)"),
                format!("Estimated ({cpu_pct:.0}% CPU load)"),
            ),
        )
    };

    let (mobo_final, mobo_live, mobo_source) = if let Some(t) = mobo_t {
        (
            t,
            true,
            tr_en_string(
                format!("Canlı Sensör ({lhm_src})"),
                format!("Live Sensor ({lhm_src})"),
            ),
        )
    } else {
        let base_mobo = gpu_temp.map(|g| g * 0.35 + 20.0).unwrap_or(35.0);
        let est = (base_mobo.clamp(28.0, 58.0) * 10.0).round() / 10.0;
        (
            est,
            false,
            tr_en(
                "Tahmini (Kasa / Yonga Seti)",
                "Estimated (Chassis / Chipset)",
            )
            .to_string(),
        )
    };

    ThermalSnapshot {
        cpu_temp_c: cpu_final,
        cpu_is_live: cpu_live,
        cpu_source,
        mobo_temp_c: mobo_final,
        mobo_is_live: mobo_live,
        mobo_source,
        gpu_temp_c: gpu_temp,
        gpu_fan_pct: gpu_fan,
        gpu_power_w: gpu_power,
        gpu_util_pct: gpu_util,
        gpu_name: if gpu_name.is_empty() {
            tr_en("Ekran Kartı", "Graphics Card").to_string()
        } else {
            gpu_name
        },
        gpu_is_live: gpu_live,
        cpu_fan_rpm: cpu_rpm,
        case_fan_rpm: case_rpm,
    }
}

pub fn apply_windows_cooling_policy(active_cooling: bool) -> (bool, String) {
    if !cfg!(windows) {
        return (
            false,
            tr_en(
                "Yalnızca Windows desteklenir.",
                "Only Windows is supported.",
            )
            .to_string(),
        );
    }
    let mode_val = if active_cooling { "1" } else { "0" };
    let mode_label = if active_cooling {
        tr_en(
            "Aktif Soğutma (Yüksek Fan Önceliği)",
            "Active Cooling (High Fan Priority)",
        )
    } else {
        tr_en("Pasif Soğutma (Sessiz Mod)", "Passive Cooling (Quiet Mode)")
    };
    let (ok1, _, err1) = run_hidden_output(
        &[
            "powercfg",
            "/setacvalueindex",
            "SCHEME_CURRENT",
            "SUB_PROCESSOR",
            "SYSCOOLPOL",
            mode_val,
        ],
        6.0,
    );
    if !ok1 {
        return (
            false,
            tr_en_string(
                format!("Soğutma ilkesi ayarlanamadı: {err1}"),
                format!("Failed to set cooling policy: {err1}"),
            ),
        );
    }
    let _ = run_hidden_output(&["powercfg", "/setactive", "SCHEME_CURRENT"], 6.0);
    (
        true,
        tr_en_string(
            format!("Windows soğutma politikası '{mode_label}' olarak uygulandı."),
            format!("Windows cooling policy applied: '{mode_label}'."),
        ),
    )
}
