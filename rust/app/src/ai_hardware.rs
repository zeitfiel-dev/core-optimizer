use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::ai_qa_library::normalize_tr;
use crate::i18n::{tr_en, tr_en_string};
use crate::scanner::get_system_specs;
use crate::win_helpers::run_hidden_output;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RamModuleInfo {
    pub manufacturer: String,
    pub part_number: String,
    pub capacity_gb: f64,
    pub speed_mhz: u32,
    pub configured_mhz: u32,
    pub ddr_type: String,
    pub slot: String,
    pub form_factor: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GpuDeviceInfo {
    pub name: String,
    pub vram_gb: f64,
    pub driver_version: String,
    pub driver_date: String,
    pub resolution: String,
    pub refresh_hz: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StorageDriveInfo {
    pub model: String,
    pub size_gb: f64,
    pub bus_type: String,
    pub media_type: String,
    pub health_status: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NetworkAdapterInfo {
    pub name: String,
    pub link_speed: String,
    pub status: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HardwareInventory {
    pub cpu_name: String,
    pub cpu_cores: u32,
    pub cpu_threads: u32,
    pub cpu_max_mhz: u32,
    pub cpu_socket: String,
    pub cpu_l3_mb: f64,
    pub motherboard: String,
    pub bios_version: String,
    pub os_version: String,
    pub directx_version: String,
    pub ram_total_gb: f64,
    pub ram_total_slots: u32,
    pub ram_modules: Vec<RamModuleInfo>,
    pub gpus: Vec<GpuDeviceInfo>,
    pub drives: Vec<StorageDriveInfo>,
    pub monitors: Vec<String>,
    pub network_adapters: Vec<NetworkAdapterInfo>,
    pub audio_devices: Vec<String>,
    pub battery_summary: String,
}

static HW_CACHE: OnceLock<Mutex<Option<HardwareInventory>>> = OnceLock::new();

fn hw_cache() -> &'static Mutex<Option<HardwareInventory>> {
    HW_CACHE.get_or_init(|| Mutex::new(None))
}

/// Maps common SMBIOS hex JEDEC vendor codes to human-readable RAM brand names.
pub fn normalize_ram_manufacturer(raw: &str) -> String {
    let t = raw.trim();
    if t.is_empty() {
        return String::new();
    }
    let up = t.to_ascii_uppercase();
    let hex_trimmed = up.trim_start_matches("0X");
    match hex_trimmed {
        "029E" | "029E0000" => "Corsair".into(),
        "04CD" => "G.Skill".into(),
        "0198" | "9801" => "Kingston".into(),
        "80AD" | "AD00" | "00AD" => "SK Hynix".into(),
        "80CE" | "CE00" | "00CE" => "Samsung".into(),
        "802C" | "2C00" => "Micron".into(),
        "859B" | "059B" => "Crucial".into(),
        "04CB" => "ADATA / XPG".into(),
        "04EF" => "Team Group".into(),
        "02FE" => "Elpida".into(),
        "014F" => "Transcend".into(),
        "03DA" => "Apacer".into(),
        "0702" => "Patriot".into(),
        "06F1" => "Lexar".into(),
        "UNKNOWN" | "UNDEFINED" | "TO BE FILLED BY O.E.M." | "NOT SPECIFIED" => String::new(),
        _ => {
            // Strip obvious placeholder strings
            if up.contains("TO BE FILLED") || up == "0000" || up == "FFFF" {
                String::new()
            } else {
                t.to_string()
            }
        }
    }
}

pub fn decode_smbios_memory_type(code: u32) -> &'static str {
    match code {
        20 => "DDR",
        21 => "DDR2",
        24 => "DDR3",
        26 => "DDR4",
        27 => "LPDDR",
        28 => "LPDDR2",
        29 => "LPDDR3",
        30 => "LPDDR4",
        34 => "DDR5",
        35 => "LPDDR5",
        _ => "",
    }
}

fn decode_form_factor(code: u32) -> &'static str {
    match code {
        8 => "DIMM",
        12 => "SO-DIMM",
        _ => "",
    }
}

fn clean_hw_str(s: &str) -> String {
    let trimmed = s.trim();
    let up = trimmed.to_ascii_uppercase();
    if trimmed.is_empty()
        || up == "UNKNOWN"
        || up == "NONE"
        || up == "DEFAULT STRING"
        || up.contains("TO BE FILLED")
        || up == "NOT SPECIFIED"
    {
        String::new()
    } else {
        trimmed.split_whitespace().collect::<Vec<_>>().join(" ")
    }
}

fn parse_cim_date_short(raw: &str) -> String {
    let digits: String = raw.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.len() >= 8 {
        format!("{}-{}-{}", &digits[0..4], &digits[4..6], &digits[6..8])
    } else {
        raw.trim().to_string()
    }
}

fn collect_hardware_inventory_fresh() -> HardwareInventory {
    let base = get_system_specs();
    let mut inv = HardwareInventory {
        cpu_name: base.cpu_name,
        motherboard: base.motherboard,
        bios_version: base.bios_version,
        os_version: base.os_version,
        directx_version: base.directx_version,
        ..Default::default()
    };

    if !cfg!(windows) {
        return inv;
    }

    // Single fast read-only CIM + Registry snapshot (~0.7-1.2s once, then cached in RAM)
    let ps = r#"[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; $OutputEncoding=[System.Text.Encoding]::UTF8;
$cpu = Get-CimInstance Win32_Processor -ErrorAction SilentlyContinue | Select-Object -First 1;
$memArr = Get-CimInstance Win32_PhysicalMemoryArray -ErrorAction SilentlyContinue | Select-Object -First 1;
$mems = @(Get-CimInstance Win32_PhysicalMemory -ErrorAction SilentlyContinue | ForEach-Object {
  @{
    mfg = [string]$_.Manufacturer;
    part = [string]$_.PartNumber;
    cap_gb = [math]::Round(([double]$_.Capacity / 1GB), 2);
    speed = [int]$_.Speed;
    cfg_speed = [int]$_.ConfiguredClockSpeed;
    smbios_type = [int]$_.SMBIOSMemoryType;
    mem_type = [int]$_.MemoryType;
    slot = [string]$_.DeviceLocator;
    ff = [int]$_.FormFactor;
  }
});
$regVram = @{};
try {
  Get-ItemProperty -Path 'HKLM:\SYSTEM\ControlSet001\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0*' -ErrorAction SilentlyContinue | ForEach-Object {
    $desc = [string]$_.DriverDesc;
    $qw = $_. 'HardwareInformation.qwMemorySize';
    if ($desc -and $qw) {
      $gb = [math]::Round(([double]$qw / 1GB), 1);
      if ($gb -gt 0) { $regVram[$desc.ToLower()] = $gb }
    }
  }
} catch {}
$gpus = @(Get-CimInstance Win32_VideoController -ErrorAction SilentlyContinue | ForEach-Object {
  $nm = [string]$_.Name;
  $vgb = if ($nm -and $regVram.ContainsKey($nm.ToLower())) { $regVram[$nm.ToLower()] } else { [math]::Round(([double]$_.AdapterRAM / 1GB), 1) };
  $res = if ($_.CurrentHorizontalResolution -and $_.CurrentVerticalResolution) { "$($_.CurrentHorizontalResolution)x$($_.CurrentVerticalResolution)" } else { "" };
  @{
    name = $nm;
    vram_gb = $vgb;
    drv_ver = [string]$_.DriverVersion;
    drv_date = if ($_.DriverDate) { $_.DriverDate.ToString('yyyy-MM-dd') } else { "" };
    res = $res;
    hz = [int]$_.CurrentRefreshRate;
  }
});
$disks = @();
try {
  $disks = @(Get-PhysicalDisk -ErrorAction Stop | ForEach-Object {
    @{
      model = [string]$_.FriendlyName;
      size_gb = [math]::Round(([double]$_.Size / 1GB), 1);
      bus = [string]$_.BusType;
      media = [string]$_.MediaType;
      health = [string]$_.HealthStatus;
    }
  });
} catch {
  $disks = @(Get-CimInstance Win32_DiskDrive -ErrorAction SilentlyContinue | ForEach-Object {
    @{
      model = [string]$_.Model;
      size_gb = [math]::Round(([double]$_.Size / 1GB), 1);
      bus = [string]$_.InterfaceType;
      media = [string]$_.MediaType;
      health = [string]$_.Status;
    }
  });
}
$mons = @();
try {
  $mons = @(Get-CimInstance -Namespace root\wmi -ClassName WmiMonitorID -ErrorAction SilentlyContinue | ForEach-Object {
    $n = ($_.UserFriendlyName | Where-Object { $_ -ne 0 } | ForEach-Object { [char]$_ }) -join '';
    if ($n.Trim()) { $n.Trim() }
  });
} catch {}
$nets = @();
try {
  $nets = @(Get-NetAdapter -Physical -ErrorAction Stop | ForEach-Object {
    @{
      name = [string]$_.InterfaceDescription;
      speed = [string]$_.LinkSpeed;
      status = [string]$_.Status;
    }
  });
} catch {
  $nets = @(Get-CimInstance Win32_NetworkAdapter -ErrorAction SilentlyContinue | Where-Object { $_.PhysicalAdapter -eq $true } | ForEach-Object {
    @{
      name = [string]$_.Name;
      speed = "";
      status = if ($_.NetEnabled) { "Up" } else { "Down" };
    }
  });
}
$auds = @(Get-CimInstance Win32_SoundDevice -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'OK' } | Select-Object -ExpandProperty Name);
$bat = Get-CimInstance Win32_Battery -ErrorAction SilentlyContinue | Select-Object -First 1;
$batStr = if ($bat) { "$($bat.Name) • %$($bat.EstimatedChargeRemaining)" } else { "" };
@{
  cpu = if ($cpu) { @{ name=[string]$cpu.Name; cores=[int]$cpu.NumberOfCores; threads=[int]$cpu.NumberOfLogicalProcessors; max_mhz=[int]$cpu.MaxClockSpeed; socket=[string]$cpu.SocketDesignation; l3_mb=[math]::Round(([double]$cpu.L3CacheSize / 1024), 1) } } else { $null };
  ram_slots = if ($memArr) { [int]$memArr.MemoryDevices } else { 0 };
  mems = $mems;
  gpus = $gpus;
  disks = $disks;
  mons = $mons;
  nets = $nets;
  auds = $auds;
  bat = $batStr;
} | ConvertTo-Json -Depth 5 -Compress"#;

    let (ok, out, _) = run_hidden_output(&["powershell", "-NoProfile", "-Command", ps], 8.0);
    if !ok {
        return inv;
    }
    let Ok(v) = serde_json::from_str::<Value>(out.trim()) else {
        return inv;
    };

    if let Some(c) = v.get("cpu").and_then(Value::as_object) {
        if let Some(n) = c.get("name").and_then(Value::as_str).map(clean_hw_str)
            && !n.is_empty()
        {
            inv.cpu_name = n;
        }
        inv.cpu_cores = c.get("cores").and_then(Value::as_u64).unwrap_or(0) as u32;
        inv.cpu_threads = c.get("threads").and_then(Value::as_u64).unwrap_or(0) as u32;
        inv.cpu_max_mhz = c.get("max_mhz").and_then(Value::as_u64).unwrap_or(0) as u32;
        inv.cpu_socket = c
            .get("socket")
            .and_then(Value::as_str)
            .map(clean_hw_str)
            .unwrap_or_default();
        inv.cpu_l3_mb = c.get("l3_mb").and_then(Value::as_f64).unwrap_or(0.0);
    }

    inv.ram_total_slots = v.get("ram_slots").and_then(Value::as_u64).unwrap_or(0) as u32;
    if let Some(arr) = v.get("mems").and_then(Value::as_array) {
        let mut total_gb = 0.0;
        for m in arr {
            let cap_gb = m.get("cap_gb").and_then(Value::as_f64).unwrap_or(0.0);
            if cap_gb <= 0.0 {
                continue;
            }
            total_gb += cap_gb;
            let smbios = m.get("smbios_type").and_then(Value::as_u64).unwrap_or(0) as u32;
            let legacy = m.get("mem_type").and_then(Value::as_u64).unwrap_or(0) as u32;
            let ddr_type = {
                let d = decode_smbios_memory_type(smbios);
                if !d.is_empty() {
                    d.to_string()
                } else {
                    decode_smbios_memory_type(legacy).to_string()
                }
            };
            inv.ram_modules.push(RamModuleInfo {
                manufacturer: normalize_ram_manufacturer(
                    m.get("mfg").and_then(Value::as_str).unwrap_or(""),
                ),
                part_number: clean_hw_str(m.get("part").and_then(Value::as_str).unwrap_or("")),
                capacity_gb: cap_gb,
                speed_mhz: m.get("speed").and_then(Value::as_u64).unwrap_or(0) as u32,
                configured_mhz: m.get("cfg_speed").and_then(Value::as_u64).unwrap_or(0) as u32,
                ddr_type,
                slot: clean_hw_str(m.get("slot").and_then(Value::as_str).unwrap_or("")),
                form_factor: decode_form_factor(
                    m.get("ff").and_then(Value::as_u64).unwrap_or(0) as u32
                )
                .to_string(),
            });
        }
        inv.ram_total_gb = total_gb;
    }

    if let Some(arr) = v.get("gpus").and_then(Value::as_array) {
        for g in arr {
            let name = clean_hw_str(g.get("name").and_then(Value::as_str).unwrap_or(""));
            if name.is_empty() {
                continue;
            }
            inv.gpus.push(GpuDeviceInfo {
                name,
                vram_gb: g.get("vram_gb").and_then(Value::as_f64).unwrap_or(0.0),
                driver_version: clean_hw_str(
                    g.get("drv_ver").and_then(Value::as_str).unwrap_or(""),
                ),
                driver_date: parse_cim_date_short(
                    g.get("drv_date").and_then(Value::as_str).unwrap_or(""),
                ),
                resolution: clean_hw_str(g.get("res").and_then(Value::as_str).unwrap_or("")),
                refresh_hz: g.get("hz").and_then(Value::as_u64).unwrap_or(0) as u32,
            });
        }
    }

    if let Some(arr) = v.get("disks").and_then(Value::as_array) {
        for d in arr {
            let model = clean_hw_str(d.get("model").and_then(Value::as_str).unwrap_or(""));
            if model.is_empty() {
                continue;
            }
            inv.drives.push(StorageDriveInfo {
                model,
                size_gb: d.get("size_gb").and_then(Value::as_f64).unwrap_or(0.0),
                bus_type: clean_hw_str(d.get("bus").and_then(Value::as_str).unwrap_or("")),
                media_type: clean_hw_str(d.get("media").and_then(Value::as_str).unwrap_or("")),
                health_status: clean_hw_str(d.get("health").and_then(Value::as_str).unwrap_or("")),
            });
        }
    }

    if let Some(arr) = v.get("mons").and_then(Value::as_array) {
        for m in arr {
            if let Some(s) = m.as_str().map(clean_hw_str)
                && !s.is_empty()
            {
                inv.monitors.push(s);
            }
        }
    }

    if let Some(arr) = v.get("nets").and_then(Value::as_array) {
        for n in arr {
            let name = clean_hw_str(n.get("name").and_then(Value::as_str).unwrap_or(""));
            if name.is_empty() {
                continue;
            }
            inv.network_adapters.push(NetworkAdapterInfo {
                name,
                link_speed: clean_hw_str(n.get("speed").and_then(Value::as_str).unwrap_or("")),
                status: clean_hw_str(n.get("status").and_then(Value::as_str).unwrap_or("")),
            });
        }
    }

    if let Some(arr) = v.get("auds").and_then(Value::as_array) {
        for a in arr {
            if let Some(s) = a.as_str().map(clean_hw_str)
                && !s.is_empty()
                && !inv.audio_devices.contains(&s)
            {
                inv.audio_devices.push(s);
            }
        }
    }

    inv.battery_summary = clean_hw_str(v.get("bat").and_then(Value::as_str).unwrap_or(""));
    inv
}

/// Returns the cached hardware inventory (collects once on first call, zero background polling).
pub fn get_hardware_inventory() -> HardwareInventory {
    if let Ok(guard) = hw_cache().lock()
        && let Some(ref cached) = *guard
    {
        return cached.clone();
    }
    let fresh = collect_hardware_inventory_fresh();
    if let Ok(mut guard) = hw_cache().lock() {
        *guard = Some(fresh.clone());
    }
    fresh
}

/// Compact, strictly anonymized hardware summary (ZERO username, hostname, serial, or IP)
/// passed to External AI (Gemini / Grok / DeepSeek / ...) when user enables anonymized context.
pub fn format_anonymized_hw_summary() -> String {
    let inv = get_hardware_inventory();
    let mut parts = Vec::new();
    if !inv.os_version.is_empty() {
        parts.push(format!("OS: {}", inv.os_version));
    }
    if !inv.cpu_name.is_empty() {
        let cores = if inv.cpu_cores > 0 {
            format!(" ({}C/{}T)", inv.cpu_cores, inv.cpu_threads)
        } else {
            String::new()
        };
        parts.push(format!("CPU: {}{cores}", inv.cpu_name));
    }
    if let Some(g) = inv.gpus.first() {
        let vram = if g.vram_gb >= 0.5 {
            format!(" ({:.0} GB VRAM)", g.vram_gb)
        } else {
            String::new()
        };
        parts.push(format!("GPU: {}{vram}", g.name));
    }
    if !inv.ram_modules.is_empty() {
        let m0 = &inv.ram_modules[0];
        let spd = if m0.configured_mhz > 0 {
            m0.configured_mhz
        } else {
            m0.speed_mhz
        };
        let ddr = if m0.ddr_type.is_empty() {
            String::new()
        } else {
            format!(" {}", m0.ddr_type)
        };
        let spd_s = if spd > 0 {
            format!(" {spd} MHz")
        } else {
            String::new()
        };
        let brand = if m0.manufacturer.is_empty() {
            String::new()
        } else {
            format!(" {}", m0.manufacturer)
        };
        let part = if m0.part_number.is_empty() {
            String::new()
        } else {
            format!(" ({})", m0.part_number)
        };
        parts.push(format!(
            "RAM: {:.0} GB ({}x{:.0}GB{ddr}{spd_s}{brand}{part})",
            inv.ram_total_gb,
            inv.ram_modules.len(),
            m0.capacity_gb
        ));
    }
    if !inv.motherboard.is_empty() && inv.motherboard != "Tespit Edilemedi" {
        parts.push(format!("Motherboard: {}", inv.motherboard));
    }
    if !inv.drives.is_empty() {
        let ds = inv
            .drives
            .iter()
            .take(3)
            .map(|d| format!("{} {:.0}GB {}", d.model, d.size_gb, d.bus_type))
            .collect::<Vec<_>>()
            .join(", ");
        parts.push(format!("Storage: {ds}"));
    }
    parts.join(" | ")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HardwareQueryKind {
    Ram,
    Cpu,
    Gpu,
    Motherboard,
    Storage,
    Display,
    Os,
    Network,
    Audio,
    FullSpecs,
}

/// Detects when a user asks about their own PC's hardware model, specs, speed, slots, or version.
/// Deliberately returns `None` for troubleshooting, comparison, advice, or live-usage questions.
pub fn classify_hardware_query(prompt: &str) -> Option<HardwareQueryKind> {
    let norm = normalize_tr(prompt);
    if norm.is_empty() {
        return None;
    }
    if norm == "/donanim" || norm == "/specs" || norm == "/sistem" {
        return Some(HardwareQueryKind::FullSpecs);
    }

    // Do NOT intercept advice, comparison, troubleshooting, thermal, or live-RAM-usage questions!
    let exclude_terms = [
        " vs ",
        "karsilastir",
        "hangisi daha iyi",
        "farki nedir",
        "uyumlu mu",
        "uyar mi",
        "destekler mi",
        "alinir mi",
        "tavsiye",
        "oner",
        "yukselt",
        "upgrade",
        "darbogaz",
        "bottleneck",
        "neden dolu",
        "neden yavas",
        "neden isin",
        "neden kas",
        "ne tuketiyor",
        "kullanim",
        "sicak",
        "derece",
        "isin",
        "termal",
        "fan",
        "macun",
        "temizle",
        "yer ac",
        "bos alan",
        "defrag",
        "trim",
        "hatasi",
        "hata",
        "error",
        "cokuyor",
        "mavi ekran",
        "bsod",
        "nasil artir",
        "nasil dusur",
        "nasil cozul",
        "nasil yapil",
        "xmp nedir",
        "hags nedir",
        "overclock",
        "undervolt",
        "ping",
        "bufferbloat",
        "dns",
        "onbellek",
        "onbelleg",
        "onbelek",
        "onbeleg",
        "cache",
        "tarayici",
        "browser",
        "brave",
        "brawe",
        "chrome",
        "firefox",
        "opera",
        "edge",
        "discord",
        "spotify",
        "yuklu uygulama",
        "kurulu uygulama",
        "kurulu mu",
        "yuklu mu",
    ];
    if exclude_terms.iter().any(|k| norm.contains(k)) {
        return None;
    }

    let full_spec_phrases = [
        "sistem ozelliklerim",
        "sistem ozellikleri",
        "bilgisayarimin ozellikleri",
        "bilgisayar ozelliklerim",
        "pc ozelliklerim",
        "pc ozellikleri",
        "donanim ozelliklerim",
        "donanimim ne",
        "donanimim nedir",
        "sistemim ne",
        "sistemim nedir",
        "bilgisayarimda ne var",
        "my pc specs",
        "my specs",
        "system specs",
        "my hardware",
    ];
    if full_spec_phrases.iter().any(|p| norm.contains(p)) {
        return Some(HardwareQueryKind::FullSpecs);
    }

    let asks_inventory = [
        "modelim",
        "modeli",
        "markam",
        "markasi",
        "nedir",
        "ne var",
        "ne takili",
        "hangi ",
        "kac mhz",
        "kac gb",
        "kac slot",
        "kac cekirdek",
        "kac thread",
        "kac hz",
        "hizi kac",
        "hizim",
        "surumum",
        "surumu",
        "versiyon",
        "ddr4 mu",
        "ddr5 mu",
        "ddr kac",
        "nvme mi",
        "sata mi",
        "ramim",
        "bellegim",
        "islemcim",
        "cpum",
        "ekran kartim",
        "gpum",
        "vramim",
        "anakartim",
        "biosum",
        "ssdim",
        "diskim",
        "monitorum",
        "ekranim",
        "cozunurlugum",
        "ag kartim",
        "wifi kartim",
        "ethernet kartim",
        "ses kartim",
        "windows surumum",
        "isletim sistemim",
        "my ram",
        "my cpu",
        "my processor",
        "my gpu",
        "my graphics",
        "my motherboard",
        "my bios",
        "my ssd",
        "my disk",
        "my storage",
        "my monitor",
        "my screen",
        "my resolution",
        "my windows",
        "what ram",
        "what cpu",
        "what gpu",
        "what motherboard",
        "what ssd",
        "what monitor",
        "what windows",
    ]
    .iter()
    .any(|k| norm.contains(k));

    if !asks_inventory {
        return None;
    }

    let has_gpu = ["ekran kart", "gpu", "vram", "grafik kart"]
        .iter()
        .any(|k| norm.contains(k));
    let has_ram = ["ddr", "dimm", "mhz", "slot"]
        .iter()
        .any(|k| norm.contains(k))
        || norm.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| {
            matches!(
                w,
                "ram"
                    | "ramim"
                    | "rami"
                    | "ramlerim"
                    | "ramin"
                    | "bellek"
                    | "bellegim"
                    | "bellegi"
                    | "bellegin"
            )
        });
    let has_cpu = ["islemci", "cpu", "cekirdek", "thread", "soket", "socket"]
        .iter()
        .any(|k| norm.contains(k));
    let has_mobo = ["anakart", "motherboard", "bios", "uefi"]
        .iter()
        .any(|k| norm.contains(k));
    let has_storage = ["ssd", "nvme", "hdd", "disk", "depolama", "storage"]
        .iter()
        .any(|k| norm.contains(k));
    let has_display = [
        "monitor",
        "ekranim",
        "cozunurluk",
        "cozunurlug",
        "kac hz",
        "refresh",
    ]
    .iter()
    .any(|k| norm.contains(k))
        && !has_gpu;
    let has_os = ["windows", "isletim sistem", "build"]
        .iter()
        .any(|k| norm.contains(k));
    let has_net = [
        "ag kart",
        "wifi kart",
        "wi-fi kart",
        "ethernet",
        "network adapter",
        "modem kart",
    ]
    .iter()
    .any(|k| norm.contains(k));
    let has_audio = ["ses kart", "audio device", "ses aygit", "hoparlor"]
        .iter()
        .any(|k| norm.contains(k));

    // If user mentions multiple major parts (e.g. "işlemcim ve ekran kartım ne"), give full summary!
    let hit_count = [
        has_ram,
        has_gpu,
        has_cpu,
        has_mobo,
        has_storage,
        has_display,
        has_os,
        has_net,
        has_audio,
    ]
    .iter()
    .filter(|&&b| b)
    .count();

    if hit_count >= 2 {
        return Some(HardwareQueryKind::FullSpecs);
    }
    if has_ram {
        return Some(HardwareQueryKind::Ram);
    }
    if has_gpu {
        return Some(HardwareQueryKind::Gpu);
    }
    if has_cpu {
        return Some(HardwareQueryKind::Cpu);
    }
    if has_mobo {
        return Some(HardwareQueryKind::Motherboard);
    }
    if has_storage {
        return Some(HardwareQueryKind::Storage);
    }
    if has_display {
        return Some(HardwareQueryKind::Display);
    }
    if has_os {
        return Some(HardwareQueryKind::Os);
    }
    if has_net {
        return Some(HardwareQueryKind::Network);
    }
    if has_audio {
        return Some(HardwareQueryKind::Audio);
    }
    None
}

fn format_ram_answer(inv: &HardwareInventory) -> Value {
    let slot_info = if inv.ram_total_slots > 0 {
        format!("{} / {} slot", inv.ram_modules.len(), inv.ram_total_slots)
    } else {
        format!("{} modül", inv.ram_modules.len())
    };

    let mut lines = Vec::new();
    let mut low_speed_hint = false;
    for (idx, m) in inv.ram_modules.iter().enumerate() {
        let brand = if m.manufacturer.is_empty() {
            tr_en("Bilinmeyen Marka", "Unknown Brand")
        } else {
            m.manufacturer.as_str()
        };
        let part = if m.part_number.is_empty() {
            String::new()
        } else {
            format!(" • Model Kodu: `{}`", m.part_number)
        };
        let ddr = if m.ddr_type.is_empty() {
            String::new()
        } else {
            format!(" {}", m.ddr_type)
        };
        let ff = if m.form_factor.is_empty() {
            String::new()
        } else {
            format!(" {}", m.form_factor)
        };
        let active_mhz = if m.configured_mhz > 0 {
            m.configured_mhz
        } else {
            m.speed_mhz
        };
        let speed_txt = if active_mhz > 0 {
            if m.speed_mhz > 0 && m.configured_mhz > 0 && m.configured_mhz < m.speed_mhz {
                low_speed_hint = true;
                format!(" • {active_mhz} MHz (desteklenen: {} MHz)", m.speed_mhz)
            } else {
                format!(" • {active_mhz} MHz")
            }
        } else {
            String::new()
        };
        if (m.ddr_type == "DDR4" && active_mhz > 0 && active_mhz <= 2400)
            || (m.ddr_type == "DDR5" && active_mhz > 0 && active_mhz <= 4800)
        {
            low_speed_hint = true;
        }
        let slot = if m.slot.is_empty() {
            format!("Slot {}", idx + 1)
        } else {
            m.slot.clone()
        };
        lines.push(format!(
            "  {}. [{}] **{}** — {:.0} GB{ddr}{ff}{speed_txt}{part}",
            idx + 1,
            slot,
            brand,
            m.capacity_gb
        ));
    }

    let detail_block = if lines.is_empty() {
        tr_en(
            "  • Ayrıntılı SMBIOS modül bilgisi okunamadı (sanal makine veya kısıtlı BIOS).",
            "  • Detailed SMBIOS module data could not be read (VM or restricted BIOS).",
        )
        .to_string()
    } else {
        lines.join("\n")
    };

    let xmp_note = if low_speed_hint {
        tr_en(
            "\n\n💡 Not: RAM hızın temel JEDEC frekansında çalışıyor olabilir — BIOS'tan **XMP / DOCP / EXPO** profilini açarak tam hızına çıkarabilirsin.",
            "\n\n💡 Tip: Your RAM may be running at base JEDEC speed — enabling **XMP / DOCP / EXPO** in BIOS unlocks its full rated speed.",
        )
    } else {
        ""
    };

    let channel_note = if inv.ram_modules.len() == 1 {
        tr_en(
            "\n• Tek modül (Single-Channel) tespit edildi — aynı modelden ikinci bir modül eklemek oyun FPS'ini belirgin artırır.",
            "\n• Single-Channel (1 stick) detected — adding a matching second stick noticeably boosts gaming FPS.",
        )
    } else if inv.ram_modules.len() >= 2 {
        tr_en(
            "\n• Çoklu modül (Dual-Channel uyumlu) yapılandırma aktif.",
            "\n• Multi-stick (Dual-Channel capable) configuration active.",
        )
    } else {
        ""
    };

    json!({
        "source": "hardware_inventory",
        "reply": tr_en_string(
            format!(
                "🧠 Bilgisayarındaki RAM Donanımı (Toplam: {:.0} GB • {slot_info}):\n{detail_block}{channel_note}{xmp_note}",
                inv.ram_total_gb
            ),
            format!(
                "🧠 Installed RAM Hardware (Total: {:.0} GB • {slot_info}):\n{detail_block}{channel_note}{xmp_note}",
                inv.ram_total_gb
            ),
        ),
        "actions": [
            { "label": tr_en("◈ Donanım Sekmesini Aç", "◈ Open Hardware Specs"), "action": "open_tool", "payload": "specs" },
            { "label": tr_en("⚡ XMP / EXPO Nedir?", "⚡ What is XMP / EXPO?"), "action": "send_prompt", "payload": tr_en("XMP profili nedir, nasıl açılır?", "What is XMP profile?") }
        ]
    })
}

fn format_cpu_answer(inv: &HardwareInventory) -> Value {
    let cores = if inv.cpu_cores > 0 {
        format!(
            "{} Çekirdek / {} İş Parçacığı",
            inv.cpu_cores, inv.cpu_threads
        )
    } else {
        "—".into()
    };
    let mhz = if inv.cpu_max_mhz > 0 {
        format!(
            "{:.2} GHz ({} MHz temel)",
            inv.cpu_max_mhz as f64 / 1000.0,
            inv.cpu_max_mhz
        )
    } else {
        "—".into()
    };
    let sock = if inv.cpu_socket.is_empty() {
        String::new()
    } else {
        format!("\n• **Soket:** {}", inv.cpu_socket)
    };
    let l3 = if inv.cpu_l3_mb >= 1.0 {
        format!("\n• **L3 Önbellek:** {:.0} MB", inv.cpu_l3_mb)
    } else {
        String::new()
    };
    json!({
        "source": "hardware_inventory",
        "reply": tr_en_string(
            format!("⚙ İşlemci (CPU) Bilgilerin:\n• **Model:** {}\n• **Çekirdek:** {cores}\n• **Temel Saat Hızı:** {mhz}{sock}{l3}", inv.cpu_name),
            format!("⚙ Processor (CPU) Details:\n• **Model:** {}\n• **Cores:** {}C / {}T\n• **Base Clock:** {mhz}{sock}{l3}", inv.cpu_name, inv.cpu_cores, inv.cpu_threads),
        ),
        "actions": [
            { "label": tr_en("◈ Donanım Sekmesini Aç", "◈ Open Hardware Specs"), "action": "open_tool", "payload": "specs" },
            { "label": tr_en("🌡 Canlı Sıcaklık Kontrolü", "🌡 Check Live Temps"), "action": "open_tool", "payload": "thermal" }
        ]
    })
}

fn format_gpu_answer(inv: &HardwareInventory) -> Value {
    let lines = if inv.gpus.is_empty() {
        tr_en(
            "  • Ekran kartı bilgisi okunamadı.",
            "  • Could not read GPU info.",
        )
        .to_string()
    } else {
        inv.gpus
            .iter()
            .enumerate()
            .map(|(i, g)| {
                let vram = if g.vram_gb >= 0.5 {
                    format!(" • VRAM: **{:.0} GB**", g.vram_gb)
                } else {
                    String::new()
                };
                let drv = if !g.driver_version.is_empty() {
                    let dt = if g.driver_date.is_empty() {
                        String::new()
                    } else {
                        format!(" ({})", g.driver_date)
                    };
                    format!("\n     Sürücü: `{}`{dt}", g.driver_version)
                } else {
                    String::new()
                };
                let mode = if !g.resolution.is_empty() && g.refresh_hz > 0 {
                    format!(" • Aktif Çıkış: {} @ {} Hz", g.resolution, g.refresh_hz)
                } else {
                    String::new()
                };
                format!("  {}. **{}**{vram}{mode}{drv}", i + 1, g.name)
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    json!({
        "source": "hardware_inventory",
        "reply": tr_en_string(
            format!("🎮 Ekran Kartı (GPU) Bilgilerin:\n{lines}\n• **DirectX:** {}", inv.directx_version),
            format!("🎮 Graphics Card (GPU) Details:\n{lines}\n• **DirectX:** {}", inv.directx_version),
        ),
        "actions": [
            { "label": tr_en("◈ Donanım Sekmesini Aç", "◈ Open Hardware Specs"), "action": "open_tool", "payload": "specs" },
            { "label": tr_en("🌡 GPU Sıcaklığını Gör", "🌡 View GPU Temp"), "action": "open_tool", "payload": "thermal" }
        ]
    })
}

fn format_motherboard_answer(inv: &HardwareInventory) -> Value {
    let slots = if inv.ram_total_slots > 0 {
        format!(
            "\n• **RAM Slotu:** {} / {} dolu",
            inv.ram_modules.len(),
            inv.ram_total_slots
        )
    } else {
        String::new()
    };
    json!({
        "source": "hardware_inventory",
        "reply": tr_en_string(
            format!("🧩 Anakart & BIOS Bilgilerin:\n• **Anakart Modeli:** {}\n• **BIOS Sürümü:** {}{slots}", inv.motherboard, inv.bios_version),
            format!("🧩 Motherboard & BIOS Details:\n• **Motherboard:** {}\n• **BIOS Version:** {}{slots}", inv.motherboard, inv.bios_version),
        ),
        "actions": [
            { "label": tr_en("◈ Donanım Sekmesini Aç", "◈ Open Hardware Specs"), "action": "open_tool", "payload": "specs" }
        ]
    })
}

fn format_storage_answer(inv: &HardwareInventory) -> Value {
    let lines = if inv.drives.is_empty() {
        tr_en(
            "  • Fiziksel disk modeli okunamadı.",
            "  • Could not read physical disk models.",
        )
        .to_string()
    } else {
        inv.drives
            .iter()
            .enumerate()
            .map(|(i, d)| {
                let cap = if d.size_gb >= 950.0 {
                    format!("{:.2} TB", d.size_gb / 1000.0)
                } else {
                    format!("{:.0} GB", d.size_gb)
                };
                let meta = [
                    d.bus_type.as_str(),
                    d.media_type.as_str(),
                    d.health_status.as_str(),
                ]
                .iter()
                .filter(|s| !s.is_empty() && **s != "Unspecified")
                .copied()
                .collect::<Vec<_>>()
                .join(" • ");
                let meta_s = if meta.is_empty() {
                    String::new()
                } else {
                    format!(" ({meta})")
                };
                format!("  {}. **{}** — {cap}{meta_s}", i + 1, d.model)
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    json!({
        "source": "hardware_inventory",
        "reply": tr_en_string(
            format!("💾 Takılı SSD & Disk Modellerin:\n{lines}"),
            format!("💾 Installed SSD & Storage Drives:\n{lines}"),
        ),
        "actions": [
            { "label": tr_en("◫ Disk Temizleme & Radar", "◫ Storage Radar & Cleanup"), "action": "nav", "payload": "cleanup" }
        ]
    })
}

fn format_display_answer(inv: &HardwareInventory) -> Value {
    let mon_names = if inv.monitors.is_empty() {
        tr_en("Standart PnP Monitör", "Standard PnP Monitor").to_string()
    } else {
        inv.monitors.join(", ")
    };
    let active_mode = inv
        .gpus
        .iter()
        .find(|g| !g.resolution.is_empty())
        .map(|g| {
            if g.refresh_hz > 0 {
                format!("{} @ **{} Hz**", g.resolution, g.refresh_hz)
            } else {
                g.resolution.clone()
            }
        })
        .unwrap_or_else(|| "—".into());
    json!({
        "source": "hardware_inventory",
        "reply": tr_en_string(
            format!("🖥 Monitör & Ekran Bilgilerin:\n• **Monitör:** {mon_names}\n• **Aktif Çözünürlük & Yenileme:** {active_mode}\n\n💡 İpucu: Monitörün 144Hz/165Hz/240Hz destekliyorsa Windows Ayarlar → Ekran → Gelişmiş Ekran bölümünden en yüksek Hz değerinin seçili olduğundan emin ol."),
            format!("🖥 Monitor & Display Details:\n• **Monitor:** {mon_names}\n• **Active Resolution & Refresh:** {active_mode}\n\n💡 Tip: Ensure the highest supported Hz is selected in Windows Settings → Display → Advanced Display."),
        ),
        "actions": [
            { "label": tr_en("◈ Donanım Sekmesini Aç", "◈ Open Hardware Specs"), "action": "open_tool", "payload": "specs" }
        ]
    })
}

fn format_os_answer(inv: &HardwareInventory) -> Value {
    json!({
        "source": "hardware_inventory",
        "reply": tr_en_string(
            format!("🪟 İşletim Sistemi Bilgilerin:\n• **Windows:** {}\n• **DirectX:** {}\n• **BIOS:** {}", inv.os_version, inv.directx_version, inv.bios_version),
            format!("🪟 Operating System Details:\n• **Windows:** {}\n• **DirectX:** {}\n• **BIOS:** {}", inv.os_version, inv.directx_version, inv.bios_version),
        ),
        "actions": [
            { "label": tr_en("◈ Donanım Sekmesini Aç", "◈ Open Hardware Specs"), "action": "open_tool", "payload": "specs" }
        ]
    })
}

fn format_network_answer(inv: &HardwareInventory) -> Value {
    let lines = if inv.network_adapters.is_empty() {
        tr_en(
            "  • Fiziksel ağ adaptörü tespit edilemedi.",
            "  • No physical network adapter detected.",
        )
        .to_string()
    } else {
        inv.network_adapters
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let spd = if n.link_speed.is_empty() {
                    String::new()
                } else {
                    format!(" • {}", n.link_speed)
                };
                format!("  {}. **{}** ({}{spd})", i + 1, n.name, n.status)
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    json!({
        "source": "hardware_inventory",
        "reply": tr_en_string(
            format!("🌐 Ağ Adaptörlerin (Ethernet / Wi-Fi):\n{lines}"),
            format!("🌐 Network Adapters (Ethernet / Wi-Fi):\n{lines}"),
        ),
        "actions": [
            { "label": tr_en("🌐 Akıllı DNS & Ağ Merkezi", "🌐 Smart DNS & Network"), "action": "nav", "payload": "dns" }
        ]
    })
}

fn format_audio_answer(inv: &HardwareInventory) -> Value {
    let lines = if inv.audio_devices.is_empty() {
        tr_en(
            "  • Ses aygıtı okunamadı.",
            "  • Could not read audio devices.",
        )
        .to_string()
    } else {
        inv.audio_devices
            .iter()
            .enumerate()
            .map(|(i, a)| format!("  {}. **{}**", i + 1, a))
            .collect::<Vec<_>>()
            .join("\n")
    };
    json!({
        "source": "hardware_inventory",
        "reply": tr_en_string(
            format!("🔊 Ses Aygıtların:\n{lines}"),
            format!("🔊 Audio Devices:\n{lines}"),
        ),
        "actions": [
            { "label": tr_en("◈ Donanım Sekmesini Aç", "◈ Open Hardware Specs"), "action": "open_tool", "payload": "specs" }
        ]
    })
}

fn format_full_specs_answer(inv: &HardwareInventory) -> Value {
    let ram_summary = if let Some(m0) = inv.ram_modules.first() {
        let spd = if m0.configured_mhz > 0 {
            m0.configured_mhz
        } else {
            m0.speed_mhz
        };
        let ddr = if m0.ddr_type.is_empty() {
            String::new()
        } else {
            format!(" {}", m0.ddr_type)
        };
        let spd_s = if spd > 0 {
            format!(" • {spd} MHz")
        } else {
            String::new()
        };
        let brand = if m0.manufacturer.is_empty() {
            String::new()
        } else {
            format!(" • {}", m0.manufacturer)
        };
        let part = if m0.part_number.is_empty() {
            String::new()
        } else {
            format!(" ({})", m0.part_number)
        };
        format!(
            "{:.0} GB ({}×{:.0} GB{ddr}{spd_s}{brand}{part})",
            inv.ram_total_gb,
            inv.ram_modules.len(),
            m0.capacity_gb
        )
    } else {
        "—".into()
    };

    let gpu_summary = if inv.gpus.is_empty() {
        "—".into()
    } else {
        inv.gpus
            .iter()
            .map(|g| {
                if g.vram_gb >= 0.5 {
                    format!("{} ({:.0} GB)", g.name, g.vram_gb)
                } else {
                    g.name.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    };

    let disk_summary = if inv.drives.is_empty() {
        "—".into()
    } else {
        inv.drives
            .iter()
            .map(|d| format!("{} ({:.0} GB {})", d.model, d.size_gb, d.bus_type))
            .collect::<Vec<_>>()
            .join(", ")
    };

    let mon_summary = {
        let name = if inv.monitors.is_empty() {
            String::new()
        } else {
            format!("{} • ", inv.monitors.join(", "))
        };
        let mode = inv
            .gpus
            .iter()
            .find(|g| !g.resolution.is_empty())
            .map(|g| format!("{} @ {} Hz", g.resolution, g.refresh_hz))
            .unwrap_or_default();
        let combined = format!("{name}{mode}");
        if combined.trim().is_empty() {
            String::new()
        } else {
            format!("\n• **Monitör:** {combined}")
        }
    };

    let bat_line = if inv.battery_summary.is_empty() {
        String::new()
    } else {
        format!("\n• **Pil:** {}", inv.battery_summary)
    };

    let cpu_cores = if inv.cpu_cores > 0 {
        format!(" ({}C/{}T)", inv.cpu_cores, inv.cpu_threads)
    } else {
        String::new()
    };

    json!({
        "source": "hardware_inventory",
        "reply": tr_en_string(
            format!(
                "◈ Bilgisayarının Tam Donanım Profili:\n• **İşlemci (CPU):** {}{cpu_cores}\n• **Ekran Kartı (GPU):** {gpu_summary}\n• **RAM Bellek:** {ram_summary}\n• **Anakart:** {}\n• **BIOS:** {}\n• **SSD / Diskler:** {disk_summary}{mon_summary}{bat_line}\n• **İşletim Sistemi:** {}",
                inv.cpu_name, inv.motherboard, inv.bios_version, inv.os_version
            ),
            format!(
                "◈ Full PC Hardware Profile:\n• **CPU:** {}{cpu_cores}\n• **GPU:** {gpu_summary}\n• **RAM:** {ram_summary}\n• **Motherboard:** {}\n• **BIOS:** {}\n• **Storage:** {disk_summary}{mon_summary}{bat_line}\n• **OS:** {}",
                inv.cpu_name, inv.motherboard, inv.bios_version, inv.os_version
            ),
        ),
        "actions": [
            { "label": tr_en("◈ Donanım Sekmesini Aç", "◈ Open Hardware Specs"), "action": "open_tool", "payload": "specs" },
            { "label": tr_en("✦ Kişisel AI Öneri Raporu", "✦ Personalized AI Report"), "action": "send_prompt", "payload": tr_en("Bana özel AI öneri raporu çıkar", "Give me a personalized AI report") }
        ]
    })
}

pub fn try_answer_hardware_query(prompt: &str) -> Option<Value> {
    let kind = classify_hardware_query(prompt)?;
    let inv = get_hardware_inventory();
    Some(match kind {
        HardwareQueryKind::Ram => format_ram_answer(&inv),
        HardwareQueryKind::Cpu => format_cpu_answer(&inv),
        HardwareQueryKind::Gpu => format_gpu_answer(&inv),
        HardwareQueryKind::Motherboard => format_motherboard_answer(&inv),
        HardwareQueryKind::Storage => format_storage_answer(&inv),
        HardwareQueryKind::Display => format_display_answer(&inv),
        HardwareQueryKind::Os => format_os_answer(&inv),
        HardwareQueryKind::Network => format_network_answer(&inv),
        HardwareQueryKind::Audio => format_audio_answer(&inv),
        HardwareQueryKind::FullSpecs => format_full_specs_answer(&inv),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_all_hardware_model_questions_accurately() {
        assert_eq!(
            classify_hardware_query("ram modelim nedir"),
            Some(HardwareQueryKind::Ram)
        );
        assert_eq!(
            classify_hardware_query("ramim kaç mhz"),
            Some(HardwareQueryKind::Ram)
        );
        assert_eq!(
            classify_hardware_query("ddr4 mü ddr5 mi kullanıyorum"),
            Some(HardwareQueryKind::Ram)
        );
        assert_eq!(
            classify_hardware_query("işlemcim ne"),
            Some(HardwareQueryKind::Cpu)
        );
        assert_eq!(
            classify_hardware_query("cpu kaç çekirdek"),
            Some(HardwareQueryKind::Cpu)
        );
        assert_eq!(
            classify_hardware_query("ekran kartım ne"),
            Some(HardwareQueryKind::Gpu)
        );
        assert_eq!(
            classify_hardware_query("vramim kaç gb"),
            Some(HardwareQueryKind::Gpu)
        );
        assert_eq!(
            classify_hardware_query("anakart modelim nedir"),
            Some(HardwareQueryKind::Motherboard)
        );
        assert_eq!(
            classify_hardware_query("bios sürümüm ne"),
            Some(HardwareQueryKind::Motherboard)
        );
        assert_eq!(
            classify_hardware_query("ssd modelim nedir"),
            Some(HardwareQueryKind::Storage)
        );
        assert_eq!(
            classify_hardware_query("monitörüm kaç hz"),
            Some(HardwareQueryKind::Display)
        );
        assert_eq!(
            classify_hardware_query("windows sürümüm ne"),
            Some(HardwareQueryKind::Os)
        );
        assert_eq!(
            classify_hardware_query("ağ kartım ne"),
            Some(HardwareQueryKind::Network)
        );
        assert_eq!(
            classify_hardware_query("ses kartım ne"),
            Some(HardwareQueryKind::Audio)
        );
        assert_eq!(
            classify_hardware_query("sistem özelliklerim neler"),
            Some(HardwareQueryKind::FullSpecs)
        );
    }

    #[test]
    fn does_not_hijack_usage_troubleshooting_or_comparison_queries() {
        assert_eq!(
            classify_hardware_query("RAM kullanımını ne tüketiyor?"),
            None
        );
        assert_eq!(
            classify_hardware_query("RAM neden boşta %50 dolu görünüyor?"),
            None
        );
        assert_eq!(
            classify_hardware_query("RTX 4070 vs RX 7800 XT hangisi daha iyi?"),
            None
        );
        assert_eq!(
            classify_hardware_query("Anakart sıcaklığı kaç derece?"),
            None
        );
        assert_eq!(
            classify_hardware_query("Bu anakarta RTX 4070 uyumlu mu?"),
            None
        );
        assert_eq!(classify_hardware_query("SSD'ye defrag yapılır mı?"), None);
        assert_eq!(classify_hardware_query("XMP nedir?"), None);
        assert_eq!(
            classify_hardware_query("brawe tarayıcı önbelleğimin ne kadar"),
            None
        );
        assert_eq!(
            classify_hardware_query("brave tarayıcı önbeleğim ne kadar"),
            None
        );
    }

    #[test]
    fn maps_jedec_vendor_codes_and_ddr_types() {
        assert_eq!(normalize_ram_manufacturer("029E"), "Corsair");
        assert_eq!(normalize_ram_manufacturer("04CD"), "G.Skill");
        assert_eq!(normalize_ram_manufacturer("0198"), "Kingston");
        assert_eq!(normalize_ram_manufacturer("80AD"), "SK Hynix");
        assert_eq!(normalize_ram_manufacturer("Kingston"), "Kingston");
        assert_eq!(normalize_ram_manufacturer("To Be Filled By O.E.M."), "");
        assert_eq!(decode_smbios_memory_type(26), "DDR4");
        assert_eq!(decode_smbios_memory_type(34), "DDR5");
    }
}
