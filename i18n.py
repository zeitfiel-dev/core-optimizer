from __future__ import annotations

from typing import Dict

LANG_TR = "tr"
LANG_EN = "en"

_CURRENT_LANG: str = LANG_TR


def get_lang() -> str:
    return _CURRENT_LANG


def set_lang(lang: str) -> None:
    global _CURRENT_LANG
    _CURRENT_LANG = LANG_EN if str(lang).lower().startswith("en") else LANG_TR


def is_en() -> bool:
    return _CURRENT_LANG == LANG_EN


def L(tr_text: str, en_text: str) -> str:
    """Aktif dile göre Türkçe veya İngilizce metin döndürür."""
    return en_text if _CURRENT_LANG == LANG_EN else tr_text


# Sabit iç anahtarlar -> sakin 5 ana sekme + gelişmiş alt araçlar için görünen metinler
NAV_LABELS: Dict[str, Dict[str, str]] = {
    LANG_TR: {
        "Kapsül Merkezi": "✦ Kapsül Merkezi",
        "Akıllı DNS": "🌐 Akıllı DNS",
        "Artık Dosyalar": "◫ Disk Temizleme",
        "Yedek & Geri Al": "↺ Yedek & Geri Al",
        "AI Asistan": "✦ AI Asistan",
        "Gelişmiş Araçlar": "⚙ Araçlar",
        # Gelişmiş Araçlar alt görünümleri
        "Genel Bakış": "◈ Genel Bakış",
        "Sistem İzleme": "◎ Sistem İzleme",
        "Geliştirici & Bloatware": "⚡ Geliştirici",
        "AI Optimizasyon": "✦ Detaylı Ayarlar",
        "Isı & Fan Kontrol": "◐ Isı & Fan",
        "Sistem Dosyaları İncele": "⛨ Sistem",
        "Sürücü Kontrolü": "⚙ Sürücüler",
    },
    LANG_EN: {
        "Kapsül Merkezi": "✦ Capsule Hub",
        "Akıllı DNS": "🌐 Smart DNS",
        "Artık Dosyalar": "◫ Disk Cleanup",
        "Yedek & Geri Al": "↺ Backup & Revert",
        "AI Asistan": "✦ AI Assistant",
        "Gelişmiş Araçlar": "⚙ Tools",
        # Advanced Tools sub-views
        "Genel Bakış": "◈ Overview",
        "Sistem İzleme": "◎ Monitor",
        "Geliştirici & Bloatware": "⚡ Dev & Bloat",
        "AI Optimizasyon": "✦ Fine Tuning",
        "Isı & Fan Kontrol": "◐ Thermal & Fan",
        "Sistem Dosyaları İncele": "⛨ System Files",
        "Sürücü Kontrolü": "⚙ Drivers",
    },
}

SECTION_TITLES: Dict[str, Dict[str, str]] = {
    LANG_TR: {
        "Kapsül Merkezi": "Core Optimizer • Hızlı Bakım & Performans Kapsülleri",
        "Akıllı DNS": "Akıllı DNS • Konum Bazlı Hız Testi & Ağ Optimizasyonu",
        "Artık Dosyalar": "C: Disk Temizleme • Çerezler, Önbellekler & Güvenli Kopyalar",
        "Yedek & Geri Al": "Snapshot Yedekleme & Tek Tıkla Geri Alma Merkezi",
        "AI Asistan": "Core Optimizer AI Komut Merkezi",
        "Gelişmiş Araçlar": "Gelişmiş Donanım, İzleme & Sistem Araçları",
        "Genel Bakış": "Sistem Sağlığı ve Donanım Özeti",
        "Sistem İzleme": "Canlı Donanım İzleme ve Sistem Radarı",
        "Geliştirici & Bloatware": "Geliştirici Disk Envanteri & Bloatware Radarı",
        "AI Optimizasyon": "Detaylı AI Performans & Windows İnce Ayarları",
        "Isı & Fan Kontrol": "Canlı Termal Sensörler & Fan Eğrisi Kontrolü",
        "Sistem Dosyaları İncele": "Windows Sistem Dosyaları Bütünlük İncelemesi",
        "Sürücü Kontrolü": "Donanım Sürücüleri Güncellik Kontrolü",
    },
    LANG_EN: {
        "Kapsül Merkezi": "Core Optimizer • Quick Health Check & Performance Capsules",
        "Akıllı DNS": "Smart DNS • Live Latency Benchmark & Network Optimizer",
        "Artık Dosyalar": "C: Disk Cleanup • Cookies, Caches & Safe Duplicates",
        "Yedek & Geri Al": "Snapshot Backups & 1-Click Revert Center",
        "AI Asistan": "Core Optimizer AI Command Hub",
        "Gelişmiş Araçlar": "Advanced Hardware, Monitoring & System Tools",
        "Genel Bakış": "System Health & Hardware Overview",
        "Sistem İzleme": "Live Hardware Monitor & System Radar",
        "Geliştirici & Bloatware": "Developer Disk Inventory & Bloatware Radar",
        "AI Optimizasyon": "Detailed AI Performance & Windows Fine Tuning",
        "Isı & Fan Kontrol": "Live Thermal Sensors & Fan Curve Control",
        "Sistem Dosyaları İncele": "Windows System Files Integrity Inspector",
        "Sürücü Kontrolü": "Hardware Drivers Freshness Checker",
    },
}

SECTION_SUBTITLES: Dict[str, Dict[str, str]] = {
    LANG_TR: {
        "Kapsül Merkezi": "Tek kapsül. Sıfır tereddüt. %100 geri alınabilir PC optimizasyonu.",
        "Akıllı DNS": "Konumuna göre en hızlı DNS sunucusunu canlı ms testiyle bul, tek tıkla uygula ve istediğin zaman geri al.",
        "Artık Dosyalar": "Yalnızca C: diskini tarar (Belgelerim hariç) — tek tıkla temizle, istediğin zaman geri al.",
        "Yedek & Geri Al": "Her optimizasyon öncesi otomatik yedek alınır — beğenmediğin her değişikliği 1 tıkla eski haline döndür.",
        "AI Asistan": "Yerel yapay zeka asistanı — kapsülleri, hızlı bakımı ve geri almayı tek komutta çalıştırın.",
        "Gelişmiş Araçlar": "Donanım profili, canlı izleme, bloatware radarı, termal fanlar, sistem bütünlüğü ve sürücüler tek düzenli merkezde.",
        "Genel Bakış": "Bilgisayarınızın gerçek sağlık özeti, canlı RAM grafiği ve sistem özellikleri.",
        "Sistem İzleme": "Canlı CPU, RAM, Disk metrikleri, suçlu radarı ve tespit edilen bulgular.",
        "Geliştirici & Bloatware": "Windows arka plan suçluları ve yerel AI / geliştirici disk envanteri.",
        "AI Optimizasyon": "Tekil Windows ayarları ve Öncesi/Sonrası doğrulama.",
        "Isı & Fan Kontrol": "Canlı işlemci, anakart ve ekran kartı sıcaklıkları (°C) ile fan soğutma profilleri.",
        "Sistem Dosyaları İncele": "Eksik veya bozuk Windows sistem dosyaları, CBS kayıtları ve servis bütünlük raporu.",
        "Sürücü Kontrolü": "Donanım sürücülerini tarar ve doğrudan resmi indirme sayfalarına yönlendirir.",
    },
    LANG_EN: {
        "Kapsül Merkezi": "One capsule. Zero guesswork. 100% reversible PC optimization.",
        "Akıllı DNS": "Benchmark live DNS latency (ms) for your location & ISP, apply in 1 click, and revert anytime.",
        "Artık Dosyalar": "Scans C: drive only (Documents & game saves excluded) — 1-click cleanup with full instant Undo.",
        "Yedek & Geri Al": "Every tweak takes an automatic snapshot first — revert any change back to normal in one click.",
        "AI Asistan": "Local offline AI assistant — launch capsules, quick health checks, or reverts with one command.",
        "Gelişmiş Araçlar": "Hardware profile, live monitor, bloatware radar, thermal fans, system integrity, and drivers in one tidy hub.",
        "Genel Bakış": "Real-time PC health summary, live RAM breakdown, and interactive hardware profile.",
        "Sistem İzleme": "Live CPU, RAM, Disk metrics, background villain radar, and actionable findings.",
        "Geliştirici & Bloatware": "Windows background villains and local AI / developer disk inventory.",
        "AI Optimizasyon": "Granular Windows performance tweaks with Before/After verification.",
        "Isı & Fan Kontrol": "Live CPU, motherboard, and GPU temperatures (°C) with interactive fan curves.",
        "Sistem Dosyaları İncele": "Missing or corrupted Windows system files, CBS logs, critical services, and SFC verification.",
        "Sürücü Kontrolü": "Scans PnP hardware drivers by age and opens official vendor download pages directly.",
    },
}


def nav_label(section_key: str) -> str:
    return NAV_LABELS.get(_CURRENT_LANG, NAV_LABELS[LANG_TR]).get(section_key, section_key)


def section_title(section_key: str) -> str:
    return SECTION_TITLES.get(_CURRENT_LANG, SECTION_TITLES[LANG_TR]).get(section_key, section_key)


def section_subtitle(section_key: str) -> str:
    return SECTION_SUBTITLES.get(_CURRENT_LANG, SECTION_SUBTITLES[LANG_TR]).get(section_key, "")
