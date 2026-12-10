use serde::Serialize;
use serde_json::{Value, json};

use crate::i18n::{tr_en, tr_en_string};
use crate::state::AppState;

#[derive(Debug, Clone, Serialize)]
pub struct ExplainCard {
    pub ok: bool,
    pub title: String,
    pub category: String,
    pub safety_badge: String,
    pub safety_level: String, // "safe" | "protected" | "info" | "caution"
    pub what_is_it: String,
    pub impact_if_changed: String,
    pub undo_info: String,
    pub action_label: String,
    pub action_type: String,
    pub action_payload: String,
}

struct KbEntry {
    id: &'static str,
    keywords: &'static [&'static str],
    title_tr: &'static str,
    title_en: &'static str,
    cat_tr: &'static str,
    cat_en: &'static str,
    safety_level: &'static str,
    safety_tr: &'static str,
    safety_en: &'static str,
    what_tr: &'static str,
    what_en: &'static str,
    impact_tr: &'static str,
    impact_en: &'static str,
    undo_tr: &'static str,
    undo_en: &'static str,
    act_label_tr: &'static str,
    act_label_en: &'static str,
    act_type: &'static str,
    act_payload: &'static str,
}

const KB: &[KbEntry] = &[
    // ==================== CORE OPTIMIZER FEATURES ====================
    KbEntry {
        id: "ecoqos",
        keywords: &[
            "ecoqos",
            "eco qos",
            "arka plan freni",
            "çekirdek öncelik",
            "cekirdek oncelik",
            "işlemci ömrü",
            "islemci omru",
            "cpu ömrü",
            "cpu omru",
            "ömrünü kısaltır",
            "omrunu kisaltir",
            "processpowerthrottling",
            "background throttle",
        ],
        title_tr: "Otomatik EcoQoS (Arka Plan Freni)",
        title_en: "Auto EcoQoS (Background Throttle)",
        cat_tr: "Performans Özelliği",
        cat_en: "Performance Feature",
        safety_level: "safe",
        safety_tr: "Donanıma Sıfır Zarar • %100 Geri Alınır",
        safety_en: "Zero Hardware Wear • 100% Reversible",
        what_tr: "Windows 10/11'in kendi resmi verimlilik API'sini (SetProcessInformation / EcoQoS) kullanarak yalnızca arka planda gereksiz CPU tüketen yardımcıları (güncelleyiciler, OEM ajanları, isteğe bağlı tarayıcılar) düşük önceliğe alır.",
        what_en: "Uses Windows' official efficiency API (SetProcessInformation / EcoQoS) to move non-essential background helpers to low priority while you game or render.",
        impact_tr: "İşlemci ömrünü KESİNLİKLE kısaltmaz; aksine arka plan yükünü azalttığı için CPU daha serin ve kararlı çalışır. Oyunlar, Anti-Cheat (Vanguard/EAC/VAC), Discord, OBS ve ses motorları koruma listesinde olduğu için hiç etkilenmez.",
        impact_en: "Does NOT reduce CPU lifespan; lowering background load keeps temperatures cooler and frame times steadier. Games, anti-cheat, Discord, OBS & audio apps are strictly protected.",
        undo_tr: "Kapsül kapandığında veya Yedek & Geri Al / 'Geri Al' butonuna bastığınızda tüm süreçler anında normal önceliğe döner.",
        undo_en: "Closing the capsule or clicking Revert immediately restores every process back to normal priority.",
        act_label_tr: "Kapsül Merkezine Git",
        act_label_en: "Open Capsules",
        act_type: "nav",
        act_payload: "home",
    },
    KbEntry {
        id: "auto_capsule",
        keywords: &[
            "otomatik kapsül",
            "otomatik kapsul",
            "auto capsule",
            "auto-capsule",
            "kapanınca geri al",
            "kapaninca geri al",
            "oyun açılınca",
            "oyun acilinca",
        ],
        title_tr: "Akıllı Otomatik Kapsül İzleyici",
        title_en: "Smart Auto-Capsule Watcher",
        cat_tr: "Otomasyon Özelliği",
        cat_en: "Automation Feature",
        safety_level: "safe",
        safety_tr: "Sıfır GPU Yükü • Otomatik Geri Alır",
        safety_en: "Zero GPU Overhead • Auto-Reverts",
        what_tr: "Bilgisayarınızda bir oyun veya kurgu programı (Premiere, DaVinci, Blender vb.) açıldığını algılayıp seçtiğiniz moda göre ya öneri gösterir ya da ilgili kapsülü otomatik başlatır.",
        what_en: "Detects when a game or editing app launches and either suggests or automatically applies the matching performance capsule.",
        impact_tr: "'Kapanınca Geri Al' seçeneği açıksa, oyundan çıktıktan kısa süre sonra (varsayılan bekleme süresi dolunca) bilgisayarınız otomatik olarak eski güç planı ve ayarlarına döner.",
        impact_en: "With 'Auto-Revert on Exit' enabled, closing your game automatically restores your original power plan and Windows settings after a brief cooldown.",
        undo_tr: "Her otomatik geçiş öncesi BackupSnapshot alınır; istediğiniz an tek tıkla geri alabilirsiniz.",
        undo_en: "Saves an automatic BackupSnapshot before switching; revert anytime in 1 click.",
        act_label_tr: "Kapsül Ayarlarını Gör",
        act_label_en: "View Capsule Controls",
        act_type: "nav",
        act_payload: "home",
    },
    KbEntry {
        id: "capsules",
        keywords: &[
            "kapsül nedir",
            "kapsul nedir",
            "oyun kapsülü",
            "oyun kapsulu",
            "kurgu kapsülü",
            "dengeli kapsül",
            "iş istasyonu",
            "is istasyonu",
            "capsule",
            "kapsüller ne",
            "kapsuller ne",
        ],
        title_tr: "Performans Kapsülleri (Oyun / Günlük / Kurgu / İş / Özel)",
        title_en: "Performance Capsules (Gaming / Daily / Editing / Work / Custom)",
        cat_tr: "Çekirdek Özellik",
        cat_en: "Core Feature",
        safety_level: "safe",
        safety_tr: "Önizlemeli • %100 Geri Alınabilir",
        safety_en: "Dry-Run Preview • 100% Reversible",
        what_tr: "Kapsüller, kullanım amacınıza göre Windows güç planını, Oyun Modu'nu, Xbox Game DVR'ı, masaüstü efektlerini, DNS önbelleğini ve isteğe bağlı EcoQoS'u tek tıkla uyumlu hâle getiren güvenli profillerdir.",
        what_en: "Capsules are 1-click reversible presets that coordinate Windows Power Plan, Game Mode, Game DVR, UI latency, DNS cache, and optional EcoQoS for your workload.",
        impact_tr: "Kapsüller fan hızınızı veya BIOS ayarlarınızı DEĞİŞTİRMEZ (fanlarınız otomatikte kalır). 'Önizle (Dry-Run)' butonuyla uygulamadan önce tam olarak hangi ayarların değişeceğini görebilirsiniz.",
        impact_en: "Capsules NEVER change your fan curve or cooling policy. Use 'Preview (Dry-Run)' to inspect every single change before applying.",
        undo_tr: "Her kapsül başlatılmadan önce tam BackupSnapshot alınır; Yedek & Geri Al sekmesinden 1 tıkla eski hâline dönersiniz.",
        undo_en: "Every run creates a full BackupSnapshot so you can revert to your exact previous state in 1 click.",
        act_label_tr: "Kapsüllere Git",
        act_label_en: "Go to Capsules",
        act_type: "nav",
        act_payload: "home",
    },
    KbEntry {
        id: "smart_dns_net",
        keywords: &[
            "akıllı dns",
            "akilli dns",
            "dns nedir",
            "bufferbloat",
            "jitter",
            "tcp",
            "tcp/ip",
            "düşük gecikme",
            "dusuk gecikme",
            "nagle",
            "ping",
            "cloudflare",
            "quad9",
            "adguard",
            "dhcp",
        ],
        title_tr: "Akıllı DNS, Bufferbloat & TCP/IP Düşük Gecikme",
        title_en: "Smart DNS, Bufferbloat & TCP/IP Low-Latency",
        cat_tr: "Ağ Optimizasyonu",
        cat_en: "Network Optimization",
        safety_level: "safe",
        safety_tr: "Otomatik Yedekli • DHCP'ye Tek Tık Dönüş",
        safety_en: "Auto-Snapshot • 1-Click DHCP Revert",
        what_tr: "Konumunuza en yakın ve en hızlı DNS sunucusunu gerçek ping testiyle ölçer. Bufferbloat testi ise internetiniz yük altındayken pinginizin ne kadar sıçradığını (oyunlarda ani lag sebebi) ölçer. TCP Düşük Gecikme modu, Windows ağ paket bekletmesini (Nagle/Throttling) azaltır.",
        what_en: "Benchmarks DNS providers live from your location, measures Bufferbloat (ping spikes under load), and optionally tunes Windows TCP/IP packet batching (Nagle/NetworkThrottlingIndex).",
        impact_tr: "İnternet hız paketinizi değiştirmez ama sayfa açılış tepkisini hızlandırır ve çevrimiçi oyunlarda paket bekletme kaynaklı mikro gecikmeleri azaltmaya yardımcı olur. İnternet kopması yaşarsanız tek tıkla eski DNS/DHCP'ye dönersiniz.",
        impact_en: "Speeds up domain lookups and reduces packet-batching micro-latency in games. Never touches your router; fully local to Windows.",
        undo_tr: "Değişiklik öncesi mevcut bağdaştırıcı DNS'i ve 4 TCP kayıt anahtarı yedeklenir; tek tıkla 'Varsayılan / DHCP'ye Dön' ile sıfırlanır.",
        undo_en: "Saves prior DNS and all 4 TCP registry keys into a BackupSnapshot; revert or switch back to DHCP in 1 click.",
        act_label_tr: "Akıllı DNS & Ağ Sekmesini Aç",
        act_label_en: "Open Smart DNS & Network",
        act_type: "nav",
        act_payload: "dns",
    },
    KbEntry {
        id: "hiberfil",
        keywords: &[
            "hiberfil",
            "hiberfil.sys",
            "hazırda beklet",
            "hazirda beklet",
            "hibernate",
            "powercfg /h",
            "uyku modu",
            "fast startup",
            "hızlı başlatma",
            "hizli baslatma",
        ],
        title_tr: "Windows Hazırda Bekletme Dosyası (hiberfil.sys)",
        title_en: "Windows Hibernation File (hiberfil.sys)",
        cat_tr: "Çok-GB Depolama Kazancı",
        cat_en: "Multi-GB Storage Recovery",
        safety_level: "safe",
        safety_tr: "Masaüstünde Güvenle Kapatılır • 1 Tıkla Geri Açılır",
        safety_en: "Safe on Desktop PCs • 1-Click Undo",
        what_tr: "Windows'un 'Hazırda Beklet' (Hibernate) özelliği açıkken RAM içeriğini diske yazmak için C: kök dizininde ayırdığı gizli sistem dosyasıdır. Genellikle 10–16 GB yer kaplar.",
        what_en: "Hidden system file on C: reserved by Windows Hibernation to dump RAM to disk (typically 10–16 GB).",
        impact_tr: "Kapatırsanız (`powercfg /h off`) 10–16 GB alan ANINDA açılır. Normal 'Uyku (Sleep)' modu ve normal kapatma çalışmaya devam eder; yalnızca 'Hazırda Beklet' ve Windows 'Hızlı Başlatma' kapanır (NVMe SSD'li masaüstü PC'de açılış farkı ~1–2 saniyedir, sistem daha temiz başlar).",
        impact_en: "Disabling frees 10–16 GB immediately. Standard Sleep and Shutdown keep working normally; only Hibernate and Fast Startup turn off (negligible on NVMe SSDs).",
        undo_tr: "Kapatmadan önce `storage_hibernate` yedeği alınır; hem işlem penceresinden hem Depolama sekmesinden hem Yedek & Geri Al'dan tek tıkla (`powercfg /h on`) geri açabilirsiniz.",
        undo_en: "Creates a `storage_hibernate` snapshot; re-enable anytime in 1 click via Backup & Undo or Storage Map.",
        act_label_tr: "Depolama & SSD Haritasını Aç",
        act_label_en: "Open Storage & Disk Map",
        act_type: "open_tool",
        act_payload: "storage",
    },
    KbEntry {
        id: "c_esd_ws",
        keywords: &[
            "c:\\esd",
            "esd",
            "windows.~ws",
            "$windows.~ws",
            "kurulum kalıntısı",
            "kurulum kalintisi",
            "yükseltme klasörü",
            "yukseltme klasoru",
        ],
        title_tr: "Windows Kurulum Kalıntıları (C:\\ESD & C:\\$Windows.~WS)",
        title_en: "Windows Setup Leftovers (C:\\ESD & C:\\$Windows.~WS)",
        cat_tr: "Çok-GB Depolama Kazancı",
        cat_en: "Multi-GB Storage Recovery",
        safety_level: "safe",
        safety_tr: "Güvenle Temizlenir • Geri Dönüşüm Kutusu",
        safety_en: "Safe to Clean • Recycle Bin",
        what_tr: "Windows Media Creation Tool veya sürüm yükseltmesi sırasında indirilen sıkıştırılmış Windows kurulum/ISO dosyalarının eski artıklarıdır (genellikle 4–6 GB).",
        what_en: "Temporary Windows installation/ISO extraction folders left behind by Windows Setup or Media Creation Tool (often 4–6 GB).",
        impact_tr: "Mevcut Windows kurulumunuz tamamlandığı için bu klasörler artık kullanılmaz; temizlenmesi Windows'a hiçbir zarar vermez ve anında birkaç GB yer kazandırır.",
        impact_en: "No longer needed once Windows is installed; cleaning them never affects your running OS and reclaims several GB immediately.",
        undo_tr: "Dosyalar kalıcı silinmez — Windows Geri Dönüşüm Kutusu'na taşınır ve Yedek & Geri Al geçmişine kaydedilir.",
        undo_en: "Moved safely to Windows Recycle Bin (never permanently deleted) and logged in Backup & Undo.",
        act_label_tr: "Depolama & SSD Haritasını Aç",
        act_label_en: "Open Storage & Disk Map",
        act_type: "open_tool",
        act_payload: "storage",
    },
    KbEntry {
        id: "c_temp_cache",
        keywords: &[
            "c:\\temp",
            "temp klasörü",
            "temp klasoru",
            "geçici dosya",
            "gecici dosya",
            "shader",
            "dxcache",
            "glcache",
            "nvidia shader",
            "c:\\amd",
            "c:\\nvidia",
        ],
        title_tr: "Geçici Klasörler (C:\\TEMP), Sürücü Kurulum & GPU Shader Önbelleği",
        title_en: "Temp Folders (C:\\TEMP), Driver Installers & GPU Shader Cache",
        cat_tr: "Depolama Temizliği",
        cat_en: "Storage Cleanup",
        safety_level: "safe",
        safety_tr: "Kilitli Dosyalar Atlanır • Geri Alınabilir",
        safety_en: "Locked Files Skipped • Reversible",
        what_tr: "`C:\\TEMP`, `C:\\AMD` ve `C:\\NVIDIA` kurulum sonrası kalan geçici/açılmış paket dosyalarıdır. `NVIDIA DXCache/GLCache` ise oyunların önceden derlediği gölgelendirici (shader) önbelleğidir.",
        what_en: "`C:\\TEMP`, `C:\\AMD`, and `C:\\NVIDIA` hold temporary/unpacked installer files. `DXCache/GLCache` holds compiled game shaders.",
        impact_tr: "Kişisel belgelerinize veya oyun kayıtlarınıza dokunmaz. Açık/kullanımdaki dosyalar otomatik atlanır. Shader önbelleği silinirse oyunlar ilk açılışta taze shader derler (hatta bozuk shader kaynaklı takılmaları çözebilir).",
        impact_en: "Never touches personal files or saves; active files are skipped automatically. Cleared shaders rebuild fresh on next game launch (often fixing shader stutter).",
        undo_tr: "Tüm dosyalar Windows Geri Dönüşüm Kutusu'na taşınır; isterseniz tek tıkla geri yükleyebilirsiniz.",
        undo_en: "Files move to Windows Recycle Bin and can be restored anytime.",
        act_label_tr: "Depolama Merkezine Git",
        act_label_en: "Open Storage Hub",
        act_type: "nav",
        act_payload: "cleanup",
    },
    KbEntry {
        id: "thermal_fan",
        keywords: &[
            "termal",
            "fan hızı",
            "fan hizi",
            "fan eğrisi",
            "fan egrisi",
            "syscoolpol",
            "aktif soğutma",
            "aktif sogutma",
            "pasif soğutma",
            "pasif sogutma",
            "soğutma ilkesi",
        ],
        title_tr: "Termal İzleme & Windows Soğutma İlkesi (SYSCOOLPOL)",
        title_en: "Thermal Monitor & Windows Cooling Policy (SYSCOOLPOL)",
        cat_tr: "Donanım İzleme",
        cat_en: "Hardware Telemetry",
        safety_level: "info",
        safety_tr: "Kapsüller Fanı Değiştirmez • BIOS Kontrolünde",
        safety_en: "Capsules Keep Auto • BIOS Controlled",
        what_tr: "GPU sıcaklık, güç (W), fan devri (%) ve sistem sıcaklık sensörlerini canlı izler. Alt kısımdaki 'Windows Soğutma İlkesi' ise yalnızca Windows'un ısınma durumunda önce fanı mı hızlandıracağını (Aktif) yoksa önce işlemci hızını mı kısacağını (Pasif/Sessiz) belirler.",
        what_en: "Displays live GPU temp/power/fan% and system thermal sensors. Windows Cooling Policy toggles only Windows' Active vs Passive thermal strategy.",
        impact_tr: "Anakart/BIOS PWM fan eğrilerine müdahale edilmez ve kapsül geçişleri fan ayarlarınızı asla değiştirmez; tüm fan kontrolü güvenle BIOS/ekran kartı sürücünüzde kalır.",
        impact_en: "Never rewrites BIOS PWM curves and capsules never touch cooling settings; fans remain safely under BIOS/GPU driver control.",
        undo_tr: "İstediğiniz zaman Termal İzleme sekmesinden 'Aktif (Varsayılan)' seçeneğine tek tıkla dönebilirsiniz.",
        undo_en: "Switch back to 'Active (Default)' anytime from the Thermal Monitor tab.",
        act_label_tr: "Termal İzlemeyi Aç",
        act_label_en: "Open Thermal Monitor",
        act_type: "open_tool",
        act_payload: "thermal",
    },
    KbEntry {
        id: "error_center_events",
        keywords: &[
            "4101",
            "nvlddmkm",
            "amdkmdag",
            "tdr",
            "kernel-power",
            "event 41",
            "dcom",
            "10016",
            "129",
            "153",
            "olay kimliği",
            "olay kimligi",
            "hata merkezi nedir",
        ],
        title_tr: "Windows Hata Merkezi & Sık Görülen Olay Kodları",
        title_en: "Windows Error Center & Common Event IDs",
        cat_tr: "Teşhis & Kararlılık",
        cat_en: "Diagnostics & Stability",
        safety_level: "info",
        safety_tr: "Salt Okunur Analiz • Gürültü Filtreli",
        safety_en: "Read-Only Audit • Noise Filtered",
        what_tr: "Windows Olay Günlüğü'ndeki karmaşık kayıtları insan diline çevirir:\n• Event 4101 (TDR): Ekran kartı sürücüsü anlık yanıt vermeyi kesip sıfırlandı (sürücü/ısı/OC kaynaklı).\n• Kernel-Power 41: Bilgisayar ani elektrik kesintisi veya donma sonrası yeniden başladı.\n• Disk/NVMe 129/153: SSD kısa süreliğine yanıt gecikmesi yaşadı.\n• DCOM 10016: Windows'un kendi zararsız izin günlüğüdür — otomatik gizlenir.",
        what_en: "Translates raw Windows Event Logs into plain causes:\n• Event 4101 (TDR): GPU driver stopped responding and recovered.\n• Kernel-Power 41: Unexpected shutdown/reboot.\n• Disk 129/153: Brief SSD I/O stall.\n• DCOM 10016: Harmless built-in Windows permission noise (filtered out).",
        impact_tr: "Hata Merkezi taraması tamamen salt-okunurdur, sisteme dokunmaz. Tespit edilen hataların altında tek tıkla 'AI ile İncele & Çöz' veya 'Raporu Dışa Aktar' (kişisel veri maskeli) seçenekleri sunulur.",
        impact_en: "Scanning is 100% read-only. Each incident offers plain-language fix steps and 1-click privacy-redacted report export.",
        undo_tr: "Salt okunur analiz aracıdır; yalnızca onayladığınız çözüm adımları yedek alınarak uygulanır.",
        undo_en: "Read-only diagnostics; fixes only run after explicit confirmation with automatic backup.",
        act_label_tr: "Windows Hata Merkezini Aç",
        act_label_en: "Open Windows Error Center",
        act_type: "nav",
        act_payload: "errors",
    },
    KbEntry {
        id: "startup_manager_feature",
        keywords: &[
            "başlangıç yöneticisi",
            "baslangic yoneticisi",
            "startupapproved",
            "sistem korumalı",
            "sistem korumali",
            "zamanlanmış görev",
            "zamanlanmis gorev",
            "hangilerini kapat",
            "hangileri güvenli",
            "hangileri guvenli",
        ],
        title_tr: "Başlangıç Uygulamaları & Zamanlanmış Görevler Yöneticisi",
        title_en: "Startup Apps & Scheduled Tasks Manager",
        cat_tr: "Açılış Hızlandırma",
        cat_en: "Boot Optimization",
        safety_level: "safe",
        safety_tr: "Kritik Öğeler Kilitli • Kayıt Silmez",
        safety_en: "OS Items Locked • Non-Destructive",
        what_tr: "Windows açılışında otomatik başlayan programları (`HKCU/HKLM Run`, Başlangıç Klasörü) ve üçüncü parti zamanlanmış görevleri tek ekranda gösterir. Kayıtları silmez; Windows Görev Yöneticisi ile aynı yerel `StartupApproved` bayrağını kullanır.",
        what_en: "Lists boot apps and third-party scheduled tasks using Windows' native `StartupApproved` toggle without deleting original registry entries.",
        impact_tr: "Windows çekirdek dosyaları (`C:\\Windows\\*`), Defender, Antivirüs, Anti-Cheat ve Realtek/GPU sürücüleri otomatik olarak 'Sistem Korumalı (Kapatılamaz)' olarak kilitlenir — yanlışlıkla sistemi bozmanız engellenir. Yalnızca OneDrive, Discord, tarayıcı güncelleyicileri ve OEM yardımcıları kapatılabilir.",
        impact_en: "Core OS binaries (`C:\\Windows\\*`), Defender, AV, anti-cheat & audio/GPU drivers are hard-locked as System Protected so you can never break Windows boot.",
        undo_tr: "Her kapatma işlemi `BackupSnapshot` alır; hem listedeki 'Etkinleştir' butonundan hem Yedek & Geri Al'dan 1 tıkla geri açılır.",
        undo_en: "Every disable creates a BackupSnapshot; re-enable in 1 click inline or from Backup & Undo.",
        act_label_tr: "Başlangıç & Görevleri Aç",
        act_label_en: "Open Startup & Tasks",
        act_type: "open_tool",
        act_payload: "startup",
    },
    KbEntry {
        id: "dry_run_and_backups",
        keywords: &[
            "önizle",
            "onizle",
            "dry-run",
            "dry run",
            "backupsnapshot",
            "kazanım geçmişi",
            "kazanim gecmisi",
            "teşhis raporu",
            "teshis raporu",
            "simge durumunda başlat",
        ],
        title_tr: "Önizleme (Dry-Run), Otomatik Yedek & Teşhis Raporu",
        title_en: "Dry-Run Preview, Auto-Backup & Diagnostic Export",
        cat_tr: "Güvenlik & Şeffaflık",
        cat_en: "Safety & Transparency",
        safety_level: "safe",
        safety_tr: "Sıfır Sürpriz • %100 Geri Alınabilir",
        safety_en: "Zero Surprises • 100% Reversible",
        what_tr: "• Önizle (Dry-Run): Tek bir ayarı bile değiştirmeden önce mevcut değer → hedef değer tablosunu gösterir.\n• Yedek & Geri Al: Her kapsül, DNS, başlangıç ve temizlik öncesi otomatik yedek tutar ve Kazanım Geçmişi'nde toplam kazancınızı gösterir.\n• Teşhis Raporu: Kullanıcı adı, PC adı ve IP adresinizi otomatik maskeleyerek foruma/desteğe yapıştırmaya hazır Markdown özeti üretir.",
        what_en: "• Dry-Run Preview shows exact before/after changes before touching Windows.\n• Backup & Undo tracks snapshots and your cumulative Value Ledger.\n• Diagnostic Report exports a privacy-redacted Markdown summary for support/forums.",
        impact_tr: "Hiçbir kişisel dosyanız (Belgelerim, Masaüstü, şifreler) taranmaz ve hiçbir veri dış sunuculara gönderilmez.",
        impact_en: "Personal folders are never touched and zero telemetry leaves your PC.",
        undo_tr: "Tüm ayarlar Yedek & Geri Al merkezinden 1 tıkla eski hâline döner.",
        undo_en: "Revert any recorded setting in 1 click from Backup & Undo.",
        act_label_tr: "Yedek & Geri Al Merkezini Aç",
        act_label_en: "Open Backup & Undo",
        act_type: "nav",
        act_payload: "backups",
    },
    KbEntry {
        id: "sfc_integrity",
        keywords: &[
            "sistem bütünlüğü",
            "sistem butunlugu",
            "sfc",
            "verifyonly",
            "cbs.log",
            "dism",
        ],
        title_tr: "Windows Sistem Bütünlüğü & SFC /verifyonly",
        title_en: "Windows System Integrity & SFC /verifyonly",
        cat_tr: "Sistem Sağlığı",
        cat_en: "System Health",
        safety_level: "info",
        safety_tr: "Salt Okunur Doğrulama",
        safety_en: "Read-Only Verification",
        what_tr: "Windows'un temel sistem dosyalarında bozulma olup olmadığını `CBS.log` kayıtlarından kontrol eder ve isterseniz salt-okunur `sfc /verifyonly` taramasını yönetici penceresinde başlatır.",
        what_en: "Checks Windows system file integrity via CBS logs and optionally launches a read-only elevated `sfc /verifyonly` scan.",
        impact_tr: "Dosyalarınızı silmez veya değiştirmez; yalnızca bozuk bir sistem dosyası varsa size haber verir.",
        impact_en: "Strictly read-only verification — never deletes or overwrites user files.",
        undo_tr: "Salt-okunur kontrol olduğu için geri alma gerektirmez.",
        undo_en: "Read-only inspection; no system state is modified.",
        act_label_tr: "Sistem Bütünlüğünü Aç",
        act_label_en: "Open System Integrity",
        act_type: "open_tool",
        act_payload: "integrity",
    },
    // ==================== COMMON STARTUP APPS & WINDOWS PROCESSES ====================
    KbEntry {
        id: "app_asus_acpower",
        keywords: &["acpowernotification", "ac power notification"],
        title_tr: "ASUS AcPowerNotification",
        title_en: "ASUS AcPowerNotification",
        cat_tr: "OEM Yardımcı Görev (ASUS)",
        cat_en: "OEM Helper Task (ASUS)",
        safety_level: "safe",
        safety_tr: "Güvenle Kapatılabilir",
        safety_en: "Safe to Disable",
        what_tr: "ASUS Armoury Crate paketinin bir parçasıdır. Özellikle dizüstü bilgisayarlarda adaptör takıldığında/çıkarıldığında ekranda güç bildirimi gösterir.",
        what_en: "Part of ASUS Armoury Crate that displays AC adapter plugged/unplugged notifications (primarily meant for laptops).",
        impact_tr: "Masaüstü bilgisayarlarda pratikte hiçbir işlevi yoktur. Kapatırsanız Windows'a, anakarta veya güç yönetimine hiçbir zararı olmaz.",
        impact_en: "Unneeded on desktop PCs. Disabling has zero impact on Windows, motherboard stability, or power delivery.",
        undo_tr: "Kapatıldığında otomatik yedek alınır; istediğiniz zaman 1 tıkla tekrar etkinleştirebilirsiniz.",
        undo_en: "Auto-backed up before disabling; re-enable anytime in 1 click.",
        act_label_tr: "Başlangıç & Görevleri Aç",
        act_label_en: "Open Startup & Tasks",
        act_type: "open_tool",
        act_payload: "startup",
    },
    KbEntry {
        id: "app_asus_armoury",
        keywords: &[
            "armourysocketserver",
            "armoury",
            "armourydevice",
            "p508poweragent",
        ],
        title_tr: "ASUS Armoury Crate / SocketServer / ROG Aygıt Yardımcısı",
        title_en: "ASUS Armoury Crate / SocketServer / ROG Peripheral Helper",
        cat_tr: "OEM Yardımcı Yazılım (ASUS)",
        cat_en: "OEM Utility (ASUS)",
        safety_level: "safe",
        safety_tr: "Windows İçin Zorunlu Değil • Güvenle Kapatılabilir",
        safety_en: "Not Required by Windows • Safe to Disable",
        what_tr: "ASUS anakart ve ROG çevre birimleri (fare/RGB/Aura Sync) için arka planda çalışan yardımcı servistir.",
        what_en: "Background helper service for ASUS motherboard/ROG Aura Sync RGB and peripheral status.",
        impact_tr: "Windows'un açılması, performansı veya donanım sürücüleri için zorunlu değildir. Kapatırsanız sistem bozulmaz; yalnızca Armoury Crate RGB efektleri veya ROG fare batarya bildirimi otomatik başlamaz.",
        impact_en: "Not required for Windows boot or core drivers. Disabling will not harm Windows; only Armoury Crate RGB/peripheral telemetry won't auto-start.",
        undo_tr: "Tek tıkla geri açılabilir ve Yedek & Geri Al kaydına işlenir.",
        undo_en: "1-click reversible via inline toggle or Backup & Undo.",
        act_label_tr: "Başlangıç & Görevleri Aç",
        act_label_en: "Open Startup & Tasks",
        act_type: "open_tool",
        act_payload: "startup",
    },
    KbEntry {
        id: "app_asus_noisecancel",
        keywords: &["noisecancelingengine", "noise canceling", "mbledsdk"],
        title_tr: "ASUS NoiseCancelingEngine",
        title_en: "ASUS NoiseCancelingEngine",
        cat_tr: "İsteğe Bağlı Ses Eklentisi (ASUS)",
        cat_en: "Optional Audio Plugin (ASUS)",
        safety_level: "safe",
        safety_tr: "Güvenle Kapatılabilir",
        safety_en: "Safe to Disable",
        what_tr: "ASUS Armoury Crate ile gelen yapay zekâ destekli mikrofon gürültü engelleme eklentisidir.",
        what_en: "Optional AI microphone noise-cancellation plugin bundled with ASUS Armoury Crate.",
        impact_tr: "Ana ses sürücünüzü (Realtek) ETKİLEMEZ — hoparlörünüz ve mikrofonunuz normal çalışmaya devam eder. Discord'un kendi gürültü engellemesini (Krisp) kullanıyorsanız bunu kapatmak arka plan yükünü azaltır.",
        impact_en: "Does NOT affect your Realtek audio driver. Speakers and mic keep working normally; safe to disable if you don't use ASUS Two-Way AI Noise Cancelation.",
        undo_tr: "İstediğiniz an 1 tıkla geri açabilirsiniz.",
        undo_en: "Re-enable anytime in 1 click.",
        act_label_tr: "Başlangıç & Görevleri Aç",
        act_label_en: "Open Startup & Tasks",
        act_type: "open_tool",
        act_payload: "startup",
    },
    KbEntry {
        id: "app_onedrive",
        keywords: &["onedrive", "onedrivestandaloneupdater", "onedrivelauncher"],
        title_tr: "Microsoft OneDrive Başlangıç & Güncelleme Görevleri",
        title_en: "Microsoft OneDrive Startup & Update Tasks",
        cat_tr: "Bulut Senkronizasyonu",
        cat_en: "Cloud Sync",
        safety_level: "safe",
        safety_tr: "OneDrive Kullanmıyorsanız Güvenle Kapatılır",
        safety_en: "Safe to Disable if Unused",
        what_tr: "Microsoft OneDrive bulut depolamasının açılış başlatıcısı, otomatik güncelleyicisi ve kullanım raporu görevleridir.",
        what_en: "Microsoft OneDrive auto-launch, standalone updater, and telemetry reporting tasks.",
        impact_tr: "OneDrive ile otomatik bulut yedekleme kullanmıyorsanız kapatılması açılışı ve arka plan disk/ağ kullanımını belirgin şekilde rahatlatır. Dosyalarınız silinmez.",
        impact_en: "Safe to disable if you don't actively sync files with OneDrive. Reduces boot/network overhead without deleting any files.",
        undo_tr: "Tek tıkla geri açılabilir.",
        undo_en: "1-click reversible anytime.",
        act_label_tr: "Başlangıç & Görevleri Aç",
        act_label_en: "Open Startup & Tasks",
        act_type: "open_tool",
        act_payload: "startup",
    },
    KbEntry {
        id: "app_explorer_shell",
        keywords: &[
            "createexplorershell",
            "explorer.exe",
            "ctfmon",
            "user_feed_synchronization",
            "msfeedssync",
        ],
        title_tr: "Windows Çekirdek Kabuk & Giriş Bileşeni",
        title_en: "Core Windows Shell & Input Component",
        cat_tr: "Zorunlu Windows Bileşeni",
        cat_en: "Essential Windows Component",
        safety_level: "protected",
        safety_tr: "Sistem Korumalı (Kapatılamaz)",
        safety_en: "System Protected (Locked)",
        what_tr: "Doğrudan `C:\\Windows\\` altından çalışan çekirdek işletim sistemi bileşenidir (ör. masaüstü kabuğu `explorer.exe` veya klavye/dil giriş yöneticisi `ctfmon.exe`).",
        what_en: "Built-in Windows OS binary under `C:\\Windows\\` (such as Desktop Shell `explorer.exe` or text/keyboard input manager `ctfmon.exe`).",
        impact_tr: "Kapatılması masaüstünün, görev çubuğunun veya klavye girişinin bozulmasına yol açabileceği için Core Optimizer bu öğeyi kilitli tutar ve kapatma seçeneği sunmaz.",
        impact_en: "Disabling could break taskbar, desktop, or keyboard input — locked read-only by Core Optimizer for your safety.",
        undo_tr: "Kilitli olduğu için değiştirilemez.",
        undo_en: "Locked read-only; cannot be modified.",
        act_label_tr: "Başlangıç & Görevleri Aç",
        act_label_en: "Open Startup & Tasks",
        act_type: "open_tool",
        act_payload: "startup",
    },
    KbEntry {
        id: "app_security_audio_gpu",
        keywords: &[
            "securityhealth",
            "rtkauduservice",
            "realtek",
            "nvcontainer",
            "eset",
            "eosv3",
            "defender",
            "vgtray",
            "vanguard",
        ],
        title_tr: "Güvenlik, Antivirüs veya Çekirdek Donanım Sürücüsü",
        title_en: "Security, Antivirus, or Core Hardware Driver",
        cat_tr: "Korumalı Sistem & Sürücü",
        cat_en: "Protected Security / Driver",
        safety_level: "protected",
        safety_tr: "Sistem Korumalı (Kapatılamaz)",
        safety_en: "System Protected (Locked)",
        what_tr: "Windows Güvenliği (`SecurityHealth`), antivirüs koruyucuları (`ESET` vb.), Realtek ses servisi (`RtkAudUService`), NVIDIA sürücü konteyneri (`nvcontainer`) veya oyun Anti-Cheat bileşenidir.",
        what_en: "Core security protection (Windows Defender, ESET), Realtek audio driver, NVIDIA container, or game anti-cheat service.",
        impact_tr: "Kapatılması bilgisayarınızı korumasız bırakabilir, sesi kesebilir veya oyunların açılmasını engelleyebilir. Bu nedenle Core Optimizer tarafından kilitlenmiştir.",
        impact_en: "Disabling could weaken security, mute audio, or block games from launching — hard-locked by Core Optimizer.",
        undo_tr: "Kilitli olduğu için yanlışlıkla kapatılamaz.",
        undo_en: "Hard-locked to prevent accidental disabling.",
        act_label_tr: "Başlangıç & Görevleri Aç",
        act_label_en: "Open Startup & Tasks",
        act_type: "open_tool",
        act_payload: "startup",
    },
    KbEntry {
        id: "app_updaters_browsers",
        keywords: &[
            "googleupdater",
            "opera",
            "skillbrains",
            "lightshot",
            "adobe",
            "ccxprocess",
            "apsdaemon",
            "discord",
            "steam",
            "spotify",
            "steelseries",
            "radminvpn",
            "gamepower",
        ],
        title_tr: "Üçüncü Parti Uygulama veya Arka Plan Güncelleyici",
        title_en: "Third-Party App or Background Updater",
        cat_tr: "İsteğe Bağlı Başlangıç Uygulaması",
        cat_en: "Optional Startup Entry",
        safety_level: "safe",
        safety_tr: "Güvenle Kapatılabilir • 1 Tıkla Geri Açılır",
        safety_en: "Safe to Disable • 1-Click Undo",
        what_tr: "Windows açılırken arka planda otomatik başlayan üçüncü parti uygulama veya otomatik güncelleme görevidir (Discord, Steam, Adobe, Opera/Google güncelleyici, çevre birimi arayüzü vb.).",
        what_en: "Optional third-party app or background updater launched at Windows login.",
        impact_tr: "Kapatırsanız program bilgisayarınızdan SİLİNMEZ ve Windows'a hiçbir zararı olmaz — yalnızca bilgisayar açılırken kendi kendine başlamaz; simgesine tıkladığınızda normal şekilde açılır.",
        impact_en: "Does NOT uninstall the app or harm Windows — it simply stops auto-launching at boot until you open it manually.",
        undo_tr: "Kapatma öncesi otomatik yedek alınır; istediğiniz zaman 1 tıkla geri açabilirsiniz.",
        undo_en: "Auto-snapshot saved; re-enable anytime in 1 click.",
        act_label_tr: "Başlangıç & Görevleri Aç",
        act_label_en: "Open Startup & Tasks",
        act_type: "open_tool",
        act_payload: "startup",
    },
];

fn entry_to_card(e: &KbEntry) -> ExplainCard {
    ExplainCard {
        ok: true,
        title: tr_en(e.title_tr, e.title_en).into(),
        category: tr_en(e.cat_tr, e.cat_en).into(),
        safety_badge: tr_en(e.safety_tr, e.safety_en).into(),
        safety_level: e.safety_level.into(),
        what_is_it: tr_en(e.what_tr, e.what_en).into(),
        impact_if_changed: tr_en(e.impact_tr, e.impact_en).into(),
        undo_info: tr_en(e.undo_tr, e.undo_en).into(),
        action_label: tr_en(e.act_label_tr, e.act_label_en).into(),
        action_type: e.act_type.into(),
        action_payload: e.act_payload.into(),
    }
}

fn find_best_kb_match(text: &str) -> Option<&'static KbEntry> {
    let low = text.to_ascii_lowercase();
    let mut best: Option<(usize, &'static KbEntry)> = None;
    for entry in KB {
        let mut score = 0usize;
        for kw in entry.keywords {
            if low.contains(kw) {
                score += kw.len().max(4);
            }
        }
        if score > 0 && best.map(|(bs, _)| score > bs).unwrap_or(true) {
            best = Some((score, entry));
        }
    }
    best.map(|(_, e)| e)
}

pub fn explain_item(
    topic: &str,
    name: &str,
    kind: &str,
    command: &str,
    protected: Option<bool>,
    hint: &str,
) -> ExplainCard {
    // 1. Direct ID match first (fast path for feature '?' buttons)
    let topic_low = topic.trim().to_ascii_lowercase();
    if let Some(exact) = KB.iter().find(|e| e.id == topic_low) {
        return entry_to_card(exact);
    }

    // 2. Keyword match across topic + name + command
    let combined = format!("{topic} {name} {command}");
    if let Some(matched) = find_best_kb_match(&combined) {
        let mut card = entry_to_card(matched);
        if !name.trim().is_empty() && matched.id.starts_with("app_") {
            card.title = name.trim().to_string();
        }
        if protected == Some(true) && card.safety_level != "protected" {
            card.safety_level = "protected".into();
            card.safety_badge =
                tr_en("Sistem Korumalı (Kapatılamaz)", "System Protected (Locked)").into();
        }
        return card;
    }

    // 3. Smart contextual fallback for any arbitrary startup/task/storage item
    let disp_title = if !name.trim().is_empty() {
        name.trim().to_string()
    } else if !topic.trim().is_empty() {
        topic.trim().to_string()
    } else {
        tr_en("Sistem Öğesi", "System Item").into()
    };

    if protected == Some(true) {
        return ExplainCard {
            ok: true,
            title: disp_title,
            category: tr_en("Korumalı Sistem Öğesi", "Protected System Item").into(),
            safety_badge: tr_en("Sistem Korumalı (Kapatılamaz)", "System Protected (Locked)").into(),
            safety_level: "protected".into(),
            what_is_it: if !hint.trim().is_empty() {
                hint.trim().to_string()
            } else {
                tr_en(
                    "Windows işletim sistemi, güvenlik koruması veya temel donanım sürücüsü ile ilişkili kritik başlangıç bileşenidir.",
                    "Critical startup entry linked to Windows OS, security protection, or core hardware drivers.",
                )
                .into()
            },
            impact_if_changed: tr_en(
                "Kapatılması sistem kararlılığını, güvenliği veya donanım işlevlerini bozabileceği için Core Optimizer bu öğeyi salt-okunur kilitli tutar.",
                "Locked read-only by Core Optimizer because disabling it could impair system stability, security, or core hardware.",
            )
            .into(),
            undo_info: tr_en(
                "Korumalı liste kapsamında olduğu için değiştirilmesine izin verilmez.",
                "Protected against modification.",
            )
            .into(),
            action_label: String::new(),
            action_type: String::new(),
            action_payload: String::new(),
        };
    }

    let kind_desc = match kind {
        "scheduled_task" => tr_en(
            "Windows Görev Zamanlayıcı üzerinden belirli aralıklarla veya oturum açılışında çalışan üçüncü parti arka plan görevidir.",
            "Third-party background task triggered on a schedule or at Windows login via Task Scheduler.",
        ),
        "hkcu_run" | "hklm_run" | "hklm_run32" => tr_en(
            "Windows açıldığında otomatik başlayan üçüncü parti kayıt defteri başlangıç uygulamasıdır.",
            "Third-party startup application launched automatically via the Windows Registry Run key.",
        ),
        "startup_folder" => tr_en(
            "Kullanıcı Başlangıç klasörüne yerleştirilmiş otomatik başlayan kısayoldur.",
            "Auto-starting shortcut placed in your Windows Startup folder.",
        ),
        _ => tr_en(
            "Core Optimizer tarafından tespit edilen isteğe bağlı sistem/uygulama öğesidir.",
            "Optional system or application entry detected by Core Optimizer.",
        ),
    };

    let cmd_note = if !command.trim().is_empty() {
        tr_en_string(
            format!("\n\nÇalıştırdığı dosya: {}", command.trim()),
            format!("\n\nExecutable: {}", command.trim()),
        )
    } else {
        String::new()
    };

    ExplainCard {
        ok: true,
        title: disp_title,
        category: tr_en("İsteğe Bağlı Uygulama / Görev", "Optional App / Task").into(),
        safety_badge: tr_en("Güvenle Kapatılabilir • 1 Tıkla Geri Açılır", "Safe to Disable • 1-Click Undo")
            .into(),
        safety_level: "safe".into(),
        what_is_it: format!(
            "{}{}{}",
            kind_desc,
            if !hint.trim().is_empty() {
                format!(" {}", hint.trim())
            } else {
                String::new()
            },
            cmd_note
        ),
        impact_if_changed: tr_en(
            "Bu öğe Windows çekirdeği için zorunlu değildir. Devre dışı bıraktığınızda program silinmez; sadece Windows açılırken kendi kendine başlamaz.",
            "Not required by Windows OS. Disabling does not uninstall the program — it only stops automatic startup at login.",
        )
        .into(),
        undo_info: tr_en(
            "Değişiklik öncesi otomatik BackupSnapshot alınır; istediğiniz zaman listeden veya Yedek & Geri Al sekmesinden 1 tıkla geri açabilirsiniz.",
            "An automatic BackupSnapshot is saved first; re-enable anytime in 1 click.",
        )
        .into(),
        action_label: tr_en("Başlangıç & Görevleri Aç", "Open Startup & Tasks").into(),
        action_type: "open_tool".into(),
        action_payload: "startup".into(),
    }
}

pub fn is_explanatory_question(prompt_low: &str) -> bool {
    let q_signals = [
        "nedir",
        "ne işe yarar",
        "ne ise yarar",
        "ne yapar",
        "ne yapıyor",
        "ne yapiyor",
        "zarar",
        "bozar",
        "bozulur",
        "kilitlen",
        "kapatırsam",
        "kapatirsam",
        "kapatmak",
        "kapatmalı",
        "kapatmali",
        "silersem",
        "silmek",
        "güvenli mi",
        "guvenli mi",
        "neden korumalı",
        "neden korumali",
        "nasıl çalışır",
        "nasil calisir",
        "ömrü",
        "omru",
        "farkı ne",
        "farki ne",
        "açıkla",
        "acikla",
        "bilgi ver",
        "what is",
        "what does",
        "safe to",
        "explain",
        "how does",
        "does it hurt",
        "lifespan",
        "?",
    ];
    q_signals.iter().any(|s| prompt_low.contains(s))
}

pub fn try_answer_knowledge_question(_state: &AppState, prompt: &str) -> Option<Value> {
    let low = prompt.trim().to_lowercase();
    if low.starts_with('/') {
        return None;
    }

    let matched_kb = find_best_kb_match(&low);
    let asking = is_explanatory_question(&low);

    // Trigger if explicitly asking an explanation OR directly naming a specific deep KB topic (like ecoqos, hiberfil, armoury, bufferbloat, 4101, ctfmon...)
    let specific_direct = [
        "ecoqos",
        "hiberfil",
        "bufferbloat",
        "acpowernotification",
        "armourysocketserver",
        "noisecancelingengine",
        "p508poweragent",
        "ctfmon",
        "4101",
        "10016",
        "syscoolpol",
        "startupapproved",
        "c:\\esd",
        "windows.~ws",
        "c:\\temp",
        "dxcache",
        "glcache",
        "dry-run",
        "backupsnapshot",
        "sfc",
        "securityhealth",
        "rtkauduservice",
        "nvcontainer",
    ]
    .iter()
    .any(|tok| low.contains(tok));

    if let Some(entry) = matched_kb
        && (asking || specific_direct)
    {
        let card = entry_to_card(entry);
        let reply = tr_en_string(
            format!(
                "📘 {} ({})\n\n• Ne İşe Yarar?\n  {}\n\n• Etkisi / Güvenlik:\n  {}\n\n• Geri Alma:\n  {}",
                card.title,
                card.safety_badge,
                card.what_is_it,
                card.impact_if_changed,
                card.undo_info
            ),
            format!(
                "📘 {} ({})\n\n• What It Does:\n  {}\n\n• Impact & Safety:\n  {}\n\n• Undo / Revert:\n  {}",
                card.title,
                card.safety_badge,
                card.what_is_it,
                card.impact_if_changed,
                card.undo_info
            ),
        );
        let mut actions = Vec::new();
        if !card.action_type.is_empty() && !card.action_label.is_empty() {
            actions.push(json!({
                "label": card.action_label,
                "action": card.action_type,
                "payload": card.action_payload,
            }));
        }
        return Some(json!({
            "reply": reply,
            "actions": actions,
        }));
    }

    // Check if the user is asking about a specific real item in their live Startup / Scheduled Tasks list!
    if asking && low.len() >= 5 {
        let rep = crate::startup_manager::scan_startup_manager();
        for it in rep.items {
            let n_low = it.name.to_ascii_lowercase();
            let base = n_low.split('-').next().unwrap_or(&n_low).trim();
            if (n_low.len() >= 4 && low.contains(&n_low)) || (base.len() >= 5 && low.contains(base))
            {
                let card = explain_item(
                    "",
                    &it.name,
                    &it.kind,
                    &it.command,
                    Some(it.protected),
                    &it.hint,
                );
                let live_st = if it.enabled {
                    tr_en("Şu an ETKİN", "Currently ENABLED")
                } else {
                    tr_en("Şu an DEVRE DIŞI", "Currently DISABLED")
                };
                let reply = tr_en_string(
                    format!(
                        "🔍 Bilgisayarında Bulunan Öğe: {} [{} • {}]\n• Durum: {}\n\n• Ne İşe Yarar?\n  {}\n\n• Kapatırsan Ne Olur?\n  {}\n\n• Geri Alma:\n  {}",
                        card.title,
                        it.source_label,
                        card.safety_badge,
                        live_st,
                        card.what_is_it,
                        card.impact_if_changed,
                        card.undo_info
                    ),
                    format!(
                        "🔍 Found on Your PC: {} [{} • {}]\n• Status: {}\n\n• What It Does:\n  {}\n\n• Impact:\n  {}\n\n• Undo:\n  {}",
                        card.title,
                        it.source_label,
                        card.safety_badge,
                        live_st,
                        card.what_is_it,
                        card.impact_if_changed,
                        card.undo_info
                    ),
                );
                return Some(json!({
                    "reply": reply,
                    "actions": [
                        {
                            "label": tr_en("🚀 Başlangıç & Görevleri Aç", "🚀 Open Startup & Tasks"),
                            "action": "open_tool",
                            "payload": "startup"
                        }
                    ]
                }));
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explains_ecoqos_and_hiberfil_accurately() {
        let c1 = explain_item("ecoqos", "", "", "", None, "");
        assert_eq!(c1.safety_level, "safe");
        assert!(c1.title.contains("EcoQoS"));

        let c2 = explain_item("", "hiberfil.sys", "", r"C:\hiberfil.sys", None, "");
        assert_eq!(c2.safety_level, "safe");
        assert!(c2.what_is_it.contains("RAM") || c2.what_is_it.contains("Hibernation"));
    }

    #[test]
    fn explains_asus_and_protected_windows_items_correctly() {
        let asus = explain_item(
            "",
            "AcPowerNotification",
            "scheduled_task",
            r"C:\Program Files (x86)\ASUS\ArmouryDevice\dll\AcPowerNotification\AcPowerNotification.exe",
            Some(false),
            "",
        );
        assert_eq!(asus.safety_level, "safe");

        let win_shell = explain_item(
            "",
            "CreateExplorerShellUnelevatedTask",
            "scheduled_task",
            r"C:\Windows\explorer.exe /NoUACCheck",
            Some(true),
            "",
        );
        assert_eq!(win_shell.safety_level, "protected");
    }

    #[test]
    fn answers_natural_turkish_questions_via_knowledge_engine() {
        let st = AppState::new("test".into(), false);
        let ans1 = try_answer_knowledge_question(&st, "EcoQoS işlemci ömrünü kısaltır mı?");
        assert!(ans1.is_some());
        let txt1 = ans1.unwrap()["reply"].as_str().unwrap().to_string();
        assert!(txt1.contains("EcoQoS"));

        let ans2 =
            try_answer_knowledge_question(&st, "ArmourySocketServer kapatırsam sistem bozulur mu?");
        assert!(ans2.is_some());

        let ans3 = try_answer_knowledge_question(&st, "/yedek");
        assert!(ans3.is_none()); // Slash commands stay on deterministic command router
    }
}
