from __future__ import annotations

import ctypes
import json
import logging
import os
import random
import re
import socket
import struct
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor, as_completed
from logging.handlers import RotatingFileHandler
from pathlib import Path
from typing import Any, Dict, List, Optional, Sequence, Tuple

from i18n import L

if sys.platform.startswith("win"):
    import winreg
else:
    winreg = None  # type: ignore[assignment]


POWER_HIGH = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c"
POWER_BALANCED = "381b4222-f694-41f0-9685-ff5bb260df2e"
POWER_SAVER = "a1841308-3541-4fab-bc81-f71556f20b4a"

_LOGGER_NAME = "CoreOptimizer"
_LOGGER_CONFIGURED = False


def get_app_data_dir() -> Path:
    appdata = os.environ.get("APPDATA")
    base = Path(appdata) if appdata else Path.home()
    folder = base / "CoreOptimizer"
    folder.mkdir(parents=True, exist_ok=True)
    return folder


def get_logger(name: str = _LOGGER_NAME) -> logging.Logger:
    """Core Optimizer için döngüsel dosya kaydı (core_optimizer.log) yapan paylaşılan logger döndürür."""
    global _LOGGER_CONFIGURED
    root_logger = logging.getLogger(_LOGGER_NAME)
    if not _LOGGER_CONFIGURED:
        root_logger.setLevel(logging.INFO)
        root_logger.propagate = False
        try:
            log_path = get_app_data_dir() / "core_optimizer.log"
            handler = RotatingFileHandler(
                str(log_path),
                maxBytes=1_000_000,
                backupCount=2,
                encoding="utf-8",
            )
            handler.setFormatter(
                logging.Formatter("%(asctime)s [%(levelname)s] %(name)s: %(message)s")
            )
            root_logger.addHandler(handler)
        except Exception:
            root_logger.addHandler(logging.NullHandler())
        _LOGGER_CONFIGURED = True

    if name == _LOGGER_NAME:
        return root_logger
    return logging.getLogger(f"{_LOGGER_NAME}.{name}")


_log = get_logger("win_helpers")


def hidden_startupinfo() -> Optional[subprocess.STARTUPINFO]:
    """Windows'ta arka plan alt süreçlerinin kesinlikle konsol penceresi açmamasını sağlar."""
    if not sys.platform.startswith("win"):
        return None
    si = subprocess.STARTUPINFO()
    si.dwFlags |= subprocess.STARTF_USESHOWWINDOW
    si.wShowWindow = 0  # SW_HIDE
    return si


def win_creationflags() -> int:
    return subprocess.CREATE_NO_WINDOW if sys.platform.startswith("win") else 0


def run_hidden_command(
    cmd: Sequence[str],
    timeout: Optional[float] = 10.0,
    encoding: Optional[str] = "utf-8",
    errors: str = "replace",
    log_failures: bool = True,
) -> Tuple[bool, str, str]:
    """Pencere açmadan güvenli alt süreç çalıştırır; (ok, stdout, error_msg) döndürür."""
    try:
        kwargs: dict = {
            "capture_output": True,
            "timeout": timeout,
            "startupinfo": hidden_startupinfo(),
            "creationflags": win_creationflags(),
        }
        if encoding is not None:
            kwargs["encoding"] = encoding
            kwargs["errors"] = errors
        proc = subprocess.run(list(cmd), **kwargs)
        out = proc.stdout if isinstance(proc.stdout, str) else (proc.stdout or b"").decode("utf-8", errors="replace")
        err = proc.stderr if isinstance(proc.stderr, str) else (proc.stderr or b"").decode("utf-8", errors="replace")
        if proc.returncode != 0:
            detail = err.strip() or out.strip() or f"exit code {proc.returncode}"
            if log_failures:
                _log.warning("Komut başarısız (%s): %s", " ".join(cmd), detail)
            return False, out, detail
        return True, out, ""
    except subprocess.TimeoutExpired:
        msg = L(f"Komut zaman aşımına uğradı ({timeout} sn): {cmd[0]}", f"Command timed out ({timeout}s): {cmd[0]}")
        if log_failures:
            _log.warning("%s", msg)
        return False, "", msg
    except OSError as exc:
        msg = f"{cmd[0]}: {exc}"
        if log_failures:
            _log.warning("Komut çalıştırılamadı (%s): %s", " ".join(cmd), exc)
        return False, "", msg
    except Exception as exc:
        msg = str(exc)
        if log_failures:
            _log.warning("Beklenmeyen alt süreç hatası (%s): %s", " ".join(cmd), exc)
        return False, "", msg


def run_hidden_output(
    cmd: Sequence[str],
    timeout: Optional[float] = 10.0,
    encoding: str = "utf-8",
    errors: str = "replace",
    log_failures: bool = True,
) -> Tuple[bool, str, str]:
    """Pencere açmadan komut çıktısını temizleyerek (ok, stripped_stdout, error_msg) döndürür."""
    ok, out, err = run_hidden_command(
        cmd,
        timeout=timeout,
        encoding=encoding,
        errors=errors,
        log_failures=log_failures,
    )
    return ok, out.strip(), err


def get_active_power_scheme(
    fallback_guid: str = "",
    fallback_name: Optional[str] = None,
) -> Tuple[str, str]:
    """Aktif Windows güç planının (GUID, görünen ad) ikilisini okur."""
    default_name = fallback_name if fallback_name is not None else L("Bilinmiyor", "Unknown")
    if not sys.platform.startswith("win"):
        return fallback_guid, default_name

    ok, out, err = run_hidden_output(["powercfg", "/getactivescheme"], timeout=5.0)
    if not ok or not out:
        if err:
            _log.warning("Aktif güç planı okunamadı: %s", err)
        return fallback_guid, (fallback_name if fallback_name is not None else L("Okunamadı", "Unavailable"))

    guid_m = re.search(r"([0-9a-fA-F-]{36})", out)
    name_m = re.search(r"\((.+?)\)", out)
    guid = guid_m.group(1).lower() if guid_m else fallback_guid
    known_names = {
        POWER_HIGH: L("Yüksek Performans", "High Performance"),
        POWER_BALANCED: L("Dengeli", "Balanced"),
        POWER_SAVER: L("Güç Tasarrufu", "Power Saver"),
    }
    name = known_names.get(guid) or (name_m.group(1).strip() if name_m else L("Özel Plan", "Custom Plan"))
    return guid, name


def set_active_power_scheme(guid: str) -> Tuple[bool, str]:
    """Windows güç planını belirtilen GUID'e geçirir; hata varsa loglar ve anlaşılır mesaj döndürür."""
    if not sys.platform.startswith("win"):
        return False, L("Güç planı ayarı yalnızca Windows'ta desteklenir.", "Power plans are only supported on Windows.")
    if not guid or not guid.strip():
        return False, L("Geçersiz güç planı GUID değeri.", "Invalid power plan GUID.")
    ok, _, err = run_hidden_command(["powercfg", "/setactive", guid.strip()], timeout=6.0)
    if not ok:
        _log.error("powercfg /setactive %s başarısız: %s", guid, err)
        return False, L(f"Güç planı değiştirilemedi: {err}", f"Could not switch power plan: {err}")
    return True, ""


def read_reg_str(hive: object, subkey: str, value_name: str, default: str = "") -> str:
    """Belirtilen HKCU/HKLM kayıt defteri dizesini güvenli okur."""
    if winreg is None or hive is None:
        return default
    try:
        with winreg.OpenKey(hive, subkey) as key:  # type: ignore[arg-type]
            val, _ = winreg.QueryValueEx(key, value_name)
            return str(val).strip()
    except FileNotFoundError:
        return default
    except OSError as exc:
        _log.debug("Registry okuma atlandı (%s\\%s): %s", subkey, value_name, exc)
        return default


def read_reg_dword(hive: object, subkey: str, value_name: str, default: Optional[int] = None) -> Optional[int]:
    """Belirtilen HKCU/HKLM kayıt defteri DWORD değerini güvenli okur."""
    if winreg is None or hive is None:
        return default
    try:
        with winreg.OpenKey(hive, subkey) as key:  # type: ignore[arg-type]
            val, _ = winreg.QueryValueEx(key, value_name)
            return int(val)
    except FileNotFoundError:
        return default
    except (OSError, ValueError, TypeError) as exc:
        _log.debug("Registry DWORD okuma atlandı (%s\\%s): %s", subkey, value_name, exc)
        return default


def read_hkcu_dword(subkey: str, value_name: str, default: Optional[int] = None) -> Optional[int]:
    return read_reg_dword(winreg.HKEY_CURRENT_USER if winreg else None, subkey, value_name, default=default)


def read_hkcu_str(subkey: str, value_name: str, default: str = "") -> str:
    return read_reg_str(winreg.HKEY_CURRENT_USER if winreg else None, subkey, value_name, default=default)


def read_hklm_dword(subkey: str, value_name: str, default: Optional[int] = None) -> Optional[int]:
    return read_reg_dword(winreg.HKEY_LOCAL_MACHINE if winreg else None, subkey, value_name, default=default)


def read_hklm_str(subkey: str, value_name: str, default: str = "") -> str:
    return read_reg_str(winreg.HKEY_LOCAL_MACHINE if winreg else None, subkey, value_name, default=default)


def write_hkcu_dword(subkey: str, value_name: str, value: int) -> Tuple[bool, str]:
    """HKCU altına REG_DWORD yazar; hata durumunda sessizce yutmak yerine loglar ve (False, mesaj) döndürür."""
    if winreg is None:
        return False, L("Kayıt defteri yalnızca Windows'ta desteklenir.", "Registry is only supported on Windows.")
    try:
        with winreg.CreateKey(winreg.HKEY_CURRENT_USER, subkey) as key:
            winreg.SetValueEx(key, value_name, 0, winreg.REG_DWORD, int(value))
        return True, ""
    except OSError as exc:
        msg = f"HKCU\\{subkey}\\{value_name}: {exc}"
        _log.error("Registry DWORD yazılamadı (%s)", msg)
        return False, msg


def write_hkcu_str(subkey: str, value_name: str, value: str) -> Tuple[bool, str]:
    """HKCU altına REG_SZ yazar; hata durumunda sessizce yutmak yerine loglar ve (False, mesaj) döndürür."""
    if winreg is None:
        return False, L("Kayıt defteri yalnızca Windows'ta desteklenir.", "Registry is only supported on Windows.")
    try:
        with winreg.CreateKey(winreg.HKEY_CURRENT_USER, subkey) as key:
            winreg.SetValueEx(key, value_name, 0, winreg.REG_SZ, str(value))
        return True, ""
    except OSError as exc:
        msg = f"HKCU\\{subkey}\\{value_name}: {exc}"
        _log.error("Registry SZ yazılamadı (%s)", msg)
        return False, msg


# ======================================================================
# AKILLI DNS (SMART DNS) — AKTİF BAĞDAŞTIRICI, CANLI UDP MS TESTİ & UYGULA
# ======================================================================
DNS_PROVIDERS: Tuple[Dict[str, str], ...] = (
    {
        "id": "cloudflare",
        "name": "Cloudflare",
        "primary": "1.1.1.1",
        "secondary": "1.0.0.1",
        "tag_tr": "En Hızlı Global Ağ & Gizlilik",
        "tag_en": "Ultra-Fast Global Network & Privacy",
        "accent": "#f97316",
    },
    {
        "id": "google",
        "name": "Google Public DNS",
        "primary": "8.8.8.8",
        "secondary": "8.8.4.4",
        "tag_tr": "Yüksek Kararlılık & Yaygın Erişim",
        "tag_en": "High Reliability & Global Anycast",
        "accent": "#38bdf8",
    },
    {
        "id": "quad9",
        "name": "Quad9",
        "primary": "9.9.9.9",
        "secondary": "149.112.112.112",
        "tag_tr": "Zararlı Alan Adı & Tehdit Engelleme",
        "tag_en": "Malware & Threat Blocking Security",
        "accent": "#a855f7",
    },
    {
        "id": "adguard",
        "name": "AdGuard DNS",
        "primary": "94.140.14.14",
        "secondary": "94.140.15.15",
        "tag_tr": "Reklam & İzleyici Engelleme",
        "tag_en": "Ad & Tracker Blocking DNS",
        "accent": "#22c55e",
    },
    {
        "id": "opendns",
        "name": "OpenDNS (Cisco)",
        "primary": "208.67.222.222",
        "secondary": "208.67.220.220",
        "tag_tr": "Kimlik Avı & Güvenli Gezinme Koruması",
        "tag_en": "Phishing & Safe Browsing Protection",
        "accent": "#f59e0b",
    },
)

_IPV4_RE = re.compile(r"^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$")


def is_valid_ipv4(ip: str) -> bool:
    m = _IPV4_RE.match(str(ip or "").strip())
    if not m:
        return False
    return all(0 <= int(g) <= 255 for g in m.groups())


def identify_dns_provider(servers: Sequence[str]) -> Tuple[str, str]:
    """Verilen IPv4 DNS listesini bilinen sağlayıcılardan biriyle eşleştirip (id, ad) döndürür."""
    norm = [str(s).strip() for s in servers if str(s).strip()]
    if not norm:
        return ("dhcp", L("Otomatik (DHCP / ISS)", "Automatic (DHCP / ISP)"))
    primary = norm[0]
    for prov in DNS_PROVIDERS:
        if primary in (prov["primary"], prov["secondary"]):
            return (prov["id"], prov["name"])
    return ("custom", L("Özel / ISS DNS", "Custom / ISP DNS"))


def get_active_network_dns() -> Dict[str, Any]:
    """İnternet bağlantısı olan aktif Windows ağ bağdaştırıcısını (Wi-Fi/Ethernet)
    ve mevcut IPv4 DNS adreslerini (veya Otomatik/DHCP durumunu) pencere açmadan okur."""
    fallback: Dict[str, Any] = {
        "ok": False,
        "adapter_name": "",
        "adapter_description": "",
        "connection_type": L("Ağ Bağlantısı", "Network"),
        "interface_index": 0,
        "interface_guid": "",
        "link_speed": "",
        "servers": [],
        "is_dhcp": True,
        "provider_id": "dhcp",
        "provider_name": L("Otomatik (DHCP / ISS)", "Automatic (DHCP / ISP)"),
        "error": "",
    }
    if not sys.platform.startswith("win"):
        fallback["error"] = L("DNS tespiti yalnızca Windows'ta desteklenir.", "DNS detection is only supported on Windows.")
        return fallback

    ps = (
        "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; "
        "$route = Get-NetRoute -DestinationPrefix '0.0.0.0/0' -ErrorAction SilentlyContinue | "
        "Sort-Object RouteMetric, InterfaceMetric | Select-Object -First 1; "
        "$adapter = $null; "
        "if ($route) { $adapter = Get-NetAdapter -InterfaceIndex $route.InterfaceIndex -ErrorAction SilentlyContinue }; "
        "if (-not $adapter) { $adapter = Get-NetAdapter -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'Up' -and $_.HardwareInterface } | Select-Object -First 1 }; "
        "if (-not $adapter) { $adapter = Get-NetAdapter -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'Up' } | Select-Object -First 1 }; "
        "if (-not $adapter) { '{}' } else { "
        "$dns = (Get-DnsClientServerAddress -InterfaceIndex $adapter.ifIndex -AddressFamily IPv4 -ErrorAction SilentlyContinue).ServerAddresses; "
        "$guid = [string]$adapter.InterfaceGuid; "
        "$regPath = \"HKLM:\\SYSTEM\\CurrentControlSet\\Services\\Tcpip\\Parameters\\Interfaces\\$guid\"; "
        "$staticNs = ''; try { $staticNs = [string](Get-ItemProperty -Path $regPath -Name NameServer -ErrorAction SilentlyContinue).NameServer } catch {}; "
        "@{ "
        "name=[string]$adapter.Name; "
        "desc=[string]$adapter.InterfaceDescription; "
        "ifIndex=[int]$adapter.ifIndex; "
        "guid=$guid; "
        "media=[string]$adapter.MediaType; "
        "phys=[string]$adapter.PhysicalMediaType; "
        "speed=[string]$adapter.LinkSpeed; "
        "servers=@($dns); "
        "staticNs=$staticNs "
        "} | ConvertTo-Json -Compress }"
    )
    ok, out, err = run_hidden_output(["powershell", "-NoProfile", "-Command", ps], timeout=10.0)
    if not ok or not out:
        fallback["error"] = err or L("Aktif ağ bağdaştırıcısı okunamadı.", "Could not detect active network adapter.")
        return fallback

    try:
        raw = json.loads(out)
    except json.JSONDecodeError as exc:
        fallback["error"] = str(exc)
        return fallback

    if not isinstance(raw, dict) or not raw.get("name"):
        fallback["error"] = L("İnternete bağlı aktif ağ bağdaştırıcısı bulunamadı.", "No active internet network adapter found.")
        return fallback

    adapter_name = str(raw.get("name", "")).strip()
    adapter_desc = str(raw.get("desc", "")).strip()
    media_blob = f"{adapter_name} {adapter_desc} {raw.get('media', '')} {raw.get('phys', '')}".lower()
    if any(k in media_blob for k in ("wi-fi", "wifi", "wireless", "802.11", "wlan")):
        conn_type = "Wi-Fi"
    else:
        conn_type = "Ethernet"

    raw_servers = raw.get("servers") or []
    if isinstance(raw_servers, str):
        raw_servers = [raw_servers]
    servers = [str(s).strip() for s in raw_servers if is_valid_ipv4(str(s).strip())]
    static_ns = str(raw.get("staticNs", "")).strip()
    is_dhcp = len(static_ns) == 0

    if is_dhcp:
        prov_id, prov_name = ("dhcp", L("Otomatik (DHCP / ISS)", "Automatic (DHCP / ISP)"))
    else:
        prov_id, prov_name = identify_dns_provider(servers)

    return {
        "ok": True,
        "adapter_name": adapter_name,
        "adapter_description": adapter_desc,
        "connection_type": conn_type,
        "interface_index": int(raw.get("ifIndex", 0) or 0),
        "interface_guid": str(raw.get("guid", "")),
        "link_speed": str(raw.get("speed", "")),
        "servers": servers,
        "is_dhcp": is_dhcp,
        "provider_id": prov_id,
        "provider_name": prov_name,
        "error": "",
    }


def _build_dns_query_packet(domain: str) -> Tuple[int, bytes]:
    """RFC 1035 standart A kaydı UDP DNS sorgu paketi oluşturur."""
    tx_id = random.randint(1, 65535)
    # Standard query, Recursion Desired (RD=1), QDCOUNT=1
    header = struct.pack("!HHHHHH", tx_id, 0x0100, 1, 0, 0, 0)
    labels = b"".join(
        bytes([len(part)]) + part.encode("ascii", errors="ignore")
        for part in domain.strip(".").split(".")
        if part
    )
    question = labels + b"\x00" + struct.pack("!HH", 1, 1)  # QTYPE=A, QCLASS=IN
    return tx_id, header + question


def measure_dns_query_ms(
    server_ip: str,
    domain: str = "google.com",
    timeout_sec: float = 1.4,
) -> Optional[float]:
    """Belirtilen IPv4 DNS sunucusuna gerçek UDP 53 alan adı çözümleme sorgusu gönderip gecikmeyi (ms) ölçer."""
    if not is_valid_ipv4(server_ip):
        return None
    tx_id, packet = _build_dns_query_packet(domain)
    sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    try:
        sock.settimeout(timeout_sec)
        t0 = time.perf_counter()
        sock.sendto(packet, (server_ip, 53))
        resp, _ = sock.recvfrom(512)
        elapsed_ms = (time.perf_counter() - t0) * 1000.0
        if len(resp) >= 12 and struct.unpack("!H", resp[:2])[0] == tx_id:
            return round(elapsed_ms, 1)
        return None
    except OSError:
        return None
    finally:
        try:
            sock.close()
        except OSError:
            pass


def benchmark_dns_providers(
    domains: Sequence[str] = ("google.com", "cloudflare.com", "microsoft.com"),
    timeout_sec: float = 1.4,
    current_dns_ip: str = "",
) -> Dict[str, Any]:
    """Cloudflare, Google, Quad9, AdGuard ve OpenDNS sunucularını paralel gerçek alan adı
    çözümleme gecikmesi (ms) ile test edip en hızlı 1. ve 2. DNS'i sıralı döndürür."""

    def _bench_single(prov: Dict[str, str]) -> Dict[str, Any]:
        primary = prov["primary"]
        secondary = prov["secondary"]
        samples: List[float] = []
        for dom in domains:
            ms = measure_dns_query_ms(primary, dom, timeout_sec=timeout_sec)
            if ms is not None:
                samples.append(ms)
        sec_ms = measure_dns_query_ms(secondary, domains[0] if domains else "google.com", timeout_sec=timeout_sec)
        total_tries = max(1, len(domains))
        success_rate = int(round((len(samples) / total_tries) * 100))
        if samples:
            samples_sorted = sorted(samples)
            # Aykırı ilk sıçramayı yumuşatmak için 3 örnekte medyan/ortalama dengesi
            avg_ms = round(sum(samples_sorted) / len(samples_sorted), 1)
            min_ms = round(samples_sorted[0], 1)
            max_ms = round(samples_sorted[-1], 1)
            reachable = True
        else:
            avg_ms = 9999.0
            min_ms = 9999.0
            max_ms = 9999.0
            reachable = False
        return {
            "id": prov["id"],
            "name": prov["name"],
            "primary": primary,
            "secondary": secondary,
            "tagline": L(prov["tag_tr"], prov["tag_en"]),
            "accent": prov["accent"],
            "avg_ms": avg_ms if reachable else None,
            "min_ms": min_ms if reachable else None,
            "max_ms": max_ms if reachable else None,
            "secondary_ms": sec_ms,
            "success_rate": success_rate,
            "reachable": reachable,
            "rank": 99,
            "badge": "",
        }

    def _bench_current(ip: str) -> Optional[float]:
        if not is_valid_ipv4(ip):
            return None
        vals = [m for m in (measure_dns_query_ms(ip, d, timeout_sec=timeout_sec) for d in domains[:2]) if m is not None]
        return round(sum(vals) / len(vals), 1) if vals else None

    results: List[Dict[str, Any]] = []
    current_avg_ms: Optional[float] = None
    with ThreadPoolExecutor(max_workers=len(DNS_PROVIDERS) + 1) as ex:
        futs = {ex.submit(_bench_single, p): p["id"] for p in DNS_PROVIDERS}
        cur_fut = ex.submit(_bench_current, current_dns_ip) if current_dns_ip else None
        for fut in as_completed(futs):
            try:
                results.append(fut.result())
            except Exception as exc:
                _log.debug("DNS benchmark hatası (%s): %s", futs[fut], exc)
        if cur_fut is not None:
            try:
                current_avg_ms = cur_fut.result()
            except Exception:
                current_avg_ms = None

    results.sort(
        key=lambda r: (
            0 if r["reachable"] else 1,
            float(r["avg_ms"]) if r["avg_ms"] is not None else 9999.0,
            -int(r["success_rate"]),
        )
    )
    for idx, row in enumerate(results, start=1):
        row["rank"] = idx
        if not row["reachable"]:
            row["badge"] = L("Erişilemedi", "Unreachable")
        elif idx == 1:
            row["badge"] = L("🏆 En Hızlı #1", "🏆 Fastest #1")
        elif idx == 2:
            row["badge"] = L("🥈 2. En Hızlı", "🥈 #2 Fastest")
        else:
            row["badge"] = f"#{idx}"

    fastest = next((r for r in results if r["reachable"]), None)
    runner_up = next((r for r in results if r["reachable"] and fastest and r["id"] != fastest["id"]), None)
    return {
        "ok": True,
        "results": results,
        "fastest": fastest,
        "runner_up": runner_up,
        "current_dns_ip": current_dns_ip,
        "current_avg_ms": current_avg_ms,
        "tested_domains": list(domains),
        "tested_at": time.strftime("%H:%M:%S"),
    }


def _run_elevated_hidden_powershell(ps_script: str) -> bool:
    """UAC onayı ile pencere göstermeden (SW_HIDE) yönetici PowerShell betiği çalıştırır."""
    if not sys.platform.startswith("win"):
        return False
    try:
        safe_arg = f'-NoProfile -WindowStyle Hidden -Command "{ps_script}"'
        rc = ctypes.windll.shell32.ShellExecuteW(
            None,
            "runas",
            "powershell.exe",
            safe_arg,
            None,
            0,  # SW_HIDE
        )
        return int(rc) > 32
    except Exception as exc:
        _log.error("Yönetici DNS komutu başlatılamadı: %s", exc)
        return False


def apply_windows_dns(
    adapter_name: str,
    servers: Optional[Sequence[str]] = None,
    set_auto: bool = False,
) -> Tuple[bool, str]:
    """Aktif Windows bağdaştırıcısına IPv4 DNS (veya Otomatik/DHCP) uygular ve ipconfig /flushdns çalıştırır."""
    if not sys.platform.startswith("win"):
        return False, L("DNS ayarı yalnızca Windows'ta desteklenir.", "DNS configuration is only supported on Windows.")

    clean_adapter = str(adapter_name or "").strip().replace('"', "").replace("'", "")
    if not clean_adapter:
        return False, L("Aktif ağ bağdaştırıcısı bulunamadı.", "Active network adapter not found.")

    clean_servers: List[str] = []
    if not set_auto:
        for ip in (servers or ()):
            s = str(ip).strip()
            if is_valid_ipv4(s) and s not in clean_servers:
                clean_servers.append(s)
        if not clean_servers:
            return False, L("Geçerli IPv4 DNS adresi belirtilmedi.", "No valid IPv4 DNS addresses provided.")

    # 1) Önce doğrudan gizli netsh dene (yönetici modunda sıfır UAC penceresiyle anında biter)
    if set_auto:
        ok1, _, err1 = run_hidden_command(
            ["netsh", "interface", "ipv4", "set", "dnsservers", f"name={clean_adapter}", "source=dhcp"],
            timeout=10.0,
        )
        direct_ok, direct_err = ok1, err1
    else:
        ok1, _, err1 = run_hidden_command(
            [
                "netsh", "interface", "ipv4", "set", "dnsservers",
                f"name={clean_adapter}", "source=static", f"address={clean_servers[0]}", "validate=no",
            ],
            timeout=10.0,
        )
        direct_ok, direct_err = ok1, err1
        if ok1 and len(clean_servers) > 1:
            ok2, _, err2 = run_hidden_command(
                [
                    "netsh", "interface", "ipv4", "add", "dnsservers",
                    f"name={clean_adapter}", f"address={clean_servers[1]}", "index=2", "validate=no",
                ],
                timeout=10.0,
            )
            if not ok2:
                _log.warning("İkincil DNS eklenemedi (%s): %s", clean_servers[1], err2)

    if direct_ok:
        run_hidden_command(["ipconfig", "/flushdns"], timeout=8.0, log_failures=False)
        return True, (
            L(f"'{clean_adapter}' otomatik (DHCP) DNS moduna alındı ve DNS önbelleği yenilendi.", f"'{clean_adapter}' reset to Automatic (DHCP) DNS and cache flushed.")
            if set_auto
            else L(f"'{clean_adapter}' DNS → {', '.join(clean_servers)} uygulandı ve DNS önbelleği yenilendi.", f"Applied DNS {', '.join(clean_servers)} to '{clean_adapter}' and flushed cache.")
        )

    # 2) Yönetici yetkisi gerekiyorsa pencere açmadan UAC onaylı PowerShell ile uygula ve doğrula
    low_err = str(direct_err or "").lower()
    needs_uac = any(
        tok in low_err
        for tok in ("elevation", "administrator", "yönetici", "yonetici", "access is denied", "erişim", "erisim", "run as")
    )
    if not needs_uac:
        # Türkçe/İngilizce farklı netsh hata metinlerinde de yönetici değilsek UAC yolunu dene
        try:
            needs_uac = not bool(ctypes.windll.shell32.IsUserAnAdmin())
        except Exception:
            needs_uac = False

    if needs_uac:
        ps_adapter = clean_adapter.replace("'", "''")
        if set_auto:
            ps_cmd = (
                f"Set-DnsClientServerAddress -InterfaceAlias '{ps_adapter}' -ResetServerAddresses; "
                "ipconfig /flushdns"
            )
        else:
            arr_lit = ",".join(f"'{ip}'" for ip in clean_servers[:2])
            ps_cmd = (
                f"Set-DnsClientServerAddress -InterfaceAlias '{ps_adapter}' -ServerAddresses @({arr_lit}); "
                "ipconfig /flushdns"
            )
        if not _run_elevated_hidden_powershell(ps_cmd):
            return False, L(
                "DNS değişikliği için yönetici (UAC) onayı iptal edildi.",
                "Administrator (UAC) approval was cancelled for DNS change.",
            )
        # Değişikliğin gerçekten uygulandığını kısa süre doğrula
        for _ in range(10):
            time.sleep(0.35)
            cur = get_active_network_dns()
            if cur.get("ok"):
                if set_auto and cur.get("is_dhcp"):
                    return True, L(
                        f"'{clean_adapter}' otomatik (DHCP) DNS moduna alındı ve DNS önbelleği yenilendi.",
                        f"'{clean_adapter}' reset to Automatic (DHCP) DNS and cache flushed.",
                    )
                if (not set_auto) and (not cur.get("is_dhcp")) and cur.get("servers") and cur["servers"][0] == clean_servers[0]:
                    return True, L(
                        f"'{clean_adapter}' DNS → {', '.join(clean_servers)} uygulandı ve DNS önbelleği yenilendi.",
                        f"Applied DNS {', '.join(clean_servers)} to '{clean_adapter}' and flushed cache.",
                    )
        return False, L(
            "DNS değişikliği doğrulanamadı — yönetici onayı reddedilmiş veya ağ bağdaştırıcısı değişmiş olabilir.",
            "Could not verify DNS change — UAC prompt may have been declined or adapter changed.",
        )

    return False, L(f"DNS değiştirilemedi: {direct_err}", f"Could not update DNS: {direct_err}")
