/* Core Optimizer — Cosmic Animated JavaScript Frontend */
(() => {
  'use strict';

  const params = new URLSearchParams(window.location.search);
  const TOKEN = params.get('token') || '';

  const I18N = {
    tr: {
      tagline: 'Tek kapsül • Sıfır tereddüt • %100 geri alınabilir',
      status_ready: 'Sistem Hazır',
      guard_on: 'Canlı Koruma',
      guard_off: 'Koruma Kapalı',
      theme_auto: 'Oto',
      btn_scan: 'Hızlı Bakım Tara',
      hero_kicker: 'OPTİMİZE ET • KORU • HIZLANDIR • GERİ AL',
      rail_gaming: 'OYUN',
      rail_balanced: 'GÜNLÜK',
      rail_editing: 'KURGU',
      rail_work: 'İŞ',
      rail_apps: 'ÖZEL',
      settings_ui_title: 'Görünüm & Test Araçları',
      settings_theme_lbl: 'Durum Teması Önizlemesi',
      settings_motion_lbl: 'Canlı Animasyon & Uyarı Testi',
      settings_motion_pause: 'Duraklat',
      settings_test_btn: 'Test Uyarısı',
      hero_quote: '"Tek kapsül. Sıfır tereddüt. Her değişiklik öncesi otomatik yedekle %100 geri alınabilir PC optimizasyonu."',
      focus_title: 'Sistem Durumu',
      focus_open_hint: 'İncele ›',
      focus_sub: 'Temel sistem sağlık kontrolleri izleniyor — yalnızca ihtiyaç varsa öneri sunulur.',
      goals_modal_title: 'Sistem Sağlık Kontrolleri',
      goals_modal_sub: 'Yalnızca ihtiyaç olan alanları seçip uygulayın — gereksiz günlük temizlik yapmaz (%100 Geri Alınabilir)',
      goals_safe_note: "Her iyileştirme öncesi otomatik yedek alınır — Yedek & Geri Al'dan döndürebilirsiniz.",
      celeb_title: 'Sistem Kontrolleri Güncel',
      celeb_sub: 'Tüm sistem kontrolleri temiz durumda.',
      btn_close: 'Kapat',
      btn_run_goals: 'Önerileri Uygula',
      flow_cpu: 'CPU YÜKÜ',
      flow_ram: 'RAM BELLEK',
      flow_disk: 'C: BOŞ ALAN',
      flow_temp: 'GPU & ISI',
      flow_goals: 'SİSTEM DURUMU',
      flow_guard: 'CANLI KORUMA',
      flow_health_lbl: 'SİSTEM',
      kpi_cpu: 'CPU Yükü',
      kpi_ram: 'RAM Bellek',
      kpi_disk: 'C: Boş Alan',
      kpi_health: 'Sistem Sağlığı',
      hub_left_title: 'Kapsüller & Kısa Sağlık',
      tab_quick: 'Kısa Sağlık',
      tab_capsules: 'Kapsüller',
      tab_findings: 'Bulgular',
      btn_goto_cleanup: 'Disk Temizlemeye Git',
      auto_cap_title: 'Akıllı Otomatik Kapsül',
      auto_mode_suggest: 'Öneri',
      auto_mode_auto: 'Otomatik',
      auto_cap_revert: 'Kapanınca Geri Al',
      ecoqos_title: 'Otomatik EcoQoS (Arka Plan Freni)',
      ecoqos_browsers: 'Tarayıcıları Dahil Et',
      ecoqos_apply_now: 'Şimdi Uygula',
      ecoqos_safe_note: 'Oyunlar, Anti-Cheat (Vanguard/EAC/VAC) ve Discord/OBS otomatik korunur.',
      btn_quick_fix: 'Seçilenleri Güvenle Düzelt (Otomatik Yedekli)',
      hub_right_title: 'Sistem Sağlık Raporu',
      btn_ai_plan: 'AI Çözüm Planı',
      health_overall: 'SAĞLIK',
      ring_click_hint: 'Tıkla: AI teşhis & otomatik çözüm',
      lbl_cache: 'Önbellek',
      lbl_dups: 'Gereksizler',
      lbl_dl: 'İndirilenler',
      top_ram_title: 'En Çok RAM Kullanan Süreçler',
      ai_banner_title: 'Core Optimizer AI Asistan',
      ai_banner_sub: 'Kişisel çevrimdışı sistem teşhis ve optimizasyon eşlikçin.',
      btn_ask_ai: "AI'ya Sor",
      insight_title: 'Bugünün AI Önerisi',
      insight_default: 'Sağlık raporuna tıklayarak başlangıç uygulamaları, arka plan WebView yükleri ve C: önbelleklerini tek onayda otomatik çözebilirsin.',
      launcher_title: 'Hızlı Kapsül Modu',
      launcher_desc: 'Oyun, dengeli günlük kullanım (film/tarayıcı/sosyal medya), kurgu veya iş istasyonu modunu tek tıkla başlat — işlem öncesi otomatik yedek alınır.',
      btn_start_capsule: 'Kapsülü Başlat',
      btn_dry_run_short: 'Önizle (Dry-Run)',
      cleanup_title: 'Depolama & Disk Temizleme Merkezi',
      cleanup_sub: 'SSD sağlığı, görsel disk haritası, önbellek temizliği, indirilenler ve geliştirici diskleri tek merkezde — %100 geri alınabilir.',
      btn_sel_all: 'Tümünü Seç',
      btn_undo_last: 'Son Temizliği Geri Al',
      btn_scan_c: 'C: Diskini Tara',
      tab_cookies: 'Çerez & Önbellek (C:)',
      tab_storage: 'SSD & Disk Haritası',
      tab_dups: 'C: Gereksiz Dosyalar',
      tab_downloads: 'İndirilenler',
      tab_devdisks: 'Geliştirici & AI Diskleri',
      devdisks_title: 'Yerel AI & Geliştirici Disk Alanları (Salt Okunur)',
      devdisks_sub: 'Ollama, HuggingFace, WSL2, npm ve Docker önbellek boyutlarını izleyin — otomatik silme yapılmaz.',
      btn_dl_select_rec: 'Önerilenleri Seç',
      btn_refresh: 'Yenile',
      dl_safe_note: 'Seçilen dosyalar kalıcı silinmez; Windows Geri Dönüşüm Kutusuna taşınır ve denetim günlüğüne kaydedilir.',
      shield_text: 'Yalnızca C: • Belgelerim Korunur',
      cleanup_safe_note: 'Temizlenen dosyalar geri alma kasasına yedeklenir — tek tıkla geri yükleyebilirsiniz.',
      btn_undo: 'Geri Al',
      btn_clean_now: 'Tek Tıkla Temizle',
      dup_safe_note: 'Seçilen kopyalar kalıcı silinmez, Windows Geri Dönüşüm Kutusuna taşınır.',
      btn_recycle_dups: 'Geri Dönüşüm Kutusuna Taşı',
      backup_title: 'Yedek & Geri Al • 1-Tık Geri Dönüş Merkezi',
      backup_sub: 'Her kapsül, DNS/TCP-IP değişikliği ve disk temizliği öncesi otomatik yedek alınır — tek tıkla eski haline dönebilirsin.',
      backup_guide_title: 'Nasıl Çalışır? (3 Adımda Geri Dönüş)',
      backup_guide_badge: '%100 Geri Alınabilir',
      backup_step1_t: 'Otomatik Yedek Oluşur',
      backup_step1_d: 'Bir kapsül, DNS/TCP-IP ayarı, ince ayar veya C: temizliği başlattığınızda mevcut ayarlarınız işlem öncesi otomatik yedeklenir.',
      backup_step2_t: 'Tek Tıkla Eski Ayarlara Dönün',
      backup_step2_d: '"Geri Al" butonu güç planı, Game DVR, DNS, başlangıç ve TCP/IP kayıt anahtarlarını birebir önceki durumuna döndürür.',
      backup_step3_t: 'Temizlenen Dosyaları Geri Yükleyin',
      backup_step3_d: 'Temizlenen önbellekler kasa yedeğinden geri yüklenir; silinen indirme/kopya dosyalar ise Windows Geri Dönüşüm Kutusunda güvenle saklanır.',
      btn_manual_snap: 'Manuel Yedek Al',
      btn_recycle_bin: 'Geri Dönüşüm Kutusu',
      snap_list_title: 'Sistem Ayar Yedekleri',
      snap_list_sub: 'Güç planı, Game DVR, DNS, başlangıç kayıtları ve TCP/IP ayarları',
      undo_list_title: 'Temizlenen Dosya Kasası',
      undo_list_sub: 'Geri yüklenebilir kasa dosyaları ve Geri Dönüşüm Kutusu geçmişi',
      ai_chat_title: 'Core Optimizer AI Komut Merkezi',
      ai_local_badge: 'YEREL NÖRAL MOTOR',
      btn_send: 'Gönder',
      cmd_catalog_title: 'Sık Sorulanlar & Komutlar',
      tool_specs: 'Donanım & İzleme',
      tool_stutter: 'Windows Hata Merkezi',
      tool_startup: 'Başlangıç & Görevler',
      tool_storage: 'SSD & Disk Haritası',
      tool_findings: 'Bulgular',
      tool_bloat: 'Arka Plan Yükleri',
      tool_opt: 'Tekil İnce Ayarlar',
      tool_thermal: 'Termal İzleme',
      tool_sys: 'Sistem Bütünlüğü',
      tool_drv: 'Sürücüler',
      nav_home: 'Kapsül',
      nav_dns: 'Akıllı DNS',
      nav_errors: 'Hata Merkezi',
      home_dns_title: 'Akıllı DNS & Ağ',
      home_dns_desc: 'Konumuna göre en hızlı DNS sunucusunu (Cloudflare, Google, Quad9, AdGuard, OpenDNS) canlı ms testiyle bul ve tek tıkla uygula.',
      home_err_title: 'Windows Hata Merkezi',
      home_err_desc: 'Windows olay günlüğündeki çökme, GPU sürücü sıfırlaması, SSD takılması ve servis hatalarını tek tıkla oku ve çöz.',
      dns_title: 'Akıllı DNS • Hız Testi & Ağ Optimizasyonu',
      dns_sub: 'Konumuna göre en hızlı DNS sunucusunu canlı ms testiyle bul, tek tıkla uygula — değişiklik öncesi otomatik Snapshot yedeği alınır.',
      btn_dns_flush: 'DNS Önbellek Temizle',
      btn_dns_bench: 'Canlı Hız Testi (ms)',
      dns_list_title: 'DNS Sağlayıcıları — Konuma Göre Canlı Gecikme Karşılaştırması',
      dns_ready_pill: 'Test İçin Hazır',
      dns_safe_note: 'Her DNS değişikliği öncesi mevcut bağdaştırıcı ve IPv4 DNS ayarınız Yedek & Geri Al (BackupSnapshot) kaydına işlenir.',
      btn_dns_revert_snap: 'Önceki DNS Yedeğine Dön',
      btn_dns_revert_auto: 'Otomatik (DHCP) DNS\'e Dön',
      netq_title: 'Bağlantı Kalitesi (Ping & Jitter) & Düşük Gecikme Modu',
      netq_ready_pill: 'Test İçin Hazır',
      btn_netq_test: 'Tümünü Tara (Ping & Bufferbloat)',
      netq_tcp_title: 'TCP/IP Düşük Gecikme Modu (Windows Ağ Yığını)',
      netq_safe_note: 'Değişiklik öncesi 4 kayıt anahtarının tam durumu (yoksa "tanımlı değil" bilgisiyle) BackupSnapshot yedeğine alınır; tek tıkla eksiksiz geri döner.',
      btn_netq_apply: 'Düşük Gecikme Modunu Uygula',
      btn_netq_revert: 'Varsayılan Ağ Ayarlarına Dön',
      nav_cleanup: 'Depolama',
      nav_backups: 'Yedek & Geri Al',
      nav_ai: 'AI Asistan',
      nav_tools: 'Araçlar',
    },
    en: {
      tagline: 'One capsule • Zero guesswork • 100% reversible',
      status_ready: 'System Ready',
      guard_on: 'Live Guard',
      guard_off: 'Guard Paused',
      theme_auto: 'Auto',
      btn_scan: 'Quick Health Scan',
      hero_kicker: 'OPTIMIZE • PROTECT • ACCELERATE • REVERT',
      rail_gaming: 'GAME',
      rail_balanced: 'DAILY',
      rail_editing: 'EDIT',
      rail_work: 'WORK',
      rail_apps: 'APPS',
      settings_ui_title: 'Appearance & Diagnostic Controls',
      settings_theme_lbl: 'Health Theme Preview',
      settings_motion_lbl: 'Live Animations & Alert Test',
      settings_motion_pause: 'Pause',
      settings_test_btn: 'Test Alert',
      hero_quote: '"One capsule. Zero guesswork. 100% reversible PC optimization with automatic snapshots before every change."',
      focus_title: 'System Status',
      focus_open_hint: 'Inspect ›',
      focus_sub: 'Core system health checks are monitored — suggestions appear only when needed.',
      goals_modal_title: 'System Health Checks',
      goals_modal_sub: 'Apply only what actually needs attention — no unnecessary daily chores (100% Reversible)',
      goals_safe_note: 'An automatic backup is saved before any change — revert anytime from Backup & Undo.',
      celeb_title: 'System Checks Healthy',
      celeb_sub: 'All core system checks are clean.',
      btn_close: 'Close',
      btn_run_goals: 'Apply Suggestions',
      flow_cpu: 'CPU LOAD',
      flow_ram: 'RAM MEMORY',
      flow_disk: 'C: FREE SPACE',
      flow_temp: 'GPU & TEMP',
      flow_goals: 'SYS STATUS',
      flow_guard: 'LIVE GUARD',
      flow_health_lbl: 'SYSTEM',
      kpi_cpu: 'CPU Load',
      kpi_ram: 'RAM Memory',
      kpi_disk: 'C: Free Space',
      kpi_health: 'System Health',
      hub_left_title: 'Capsules & Quick Health',
      tab_quick: 'Quick Health',
      tab_capsules: 'Capsules',
      tab_findings: 'Findings',
      btn_goto_cleanup: 'Open Disk Cleanup',
      auto_cap_title: 'Smart Auto-Capsule',
      auto_mode_suggest: 'Suggest',
      auto_mode_auto: 'Auto',
      auto_cap_revert: 'Auto-Revert on Exit',
      ecoqos_title: 'Auto EcoQoS (Background Throttle)',
      ecoqos_browsers: 'Include Browsers',
      ecoqos_apply_now: 'Apply Now',
      ecoqos_safe_note: 'Games, Anti-Cheat (Vanguard/EAC/VAC), and Discord/OBS are always protected.',
      btn_quick_fix: 'Fix Selected Safely (Auto-Snapshot)',
      hub_right_title: 'System Health Report',
      btn_ai_plan: 'AI Fix Plan',
      health_overall: 'HEALTH',
      ring_click_hint: 'Click: AI diagnosis & automatic fixes',
      lbl_cache: 'Caches',
      lbl_dups: 'Duplicates',
      lbl_dl: 'Downloads',
      top_ram_title: 'Top Memory-Consuming Processes',
      ai_banner_title: 'Core Optimizer AI Assistant',
      ai_banner_sub: 'Your offline local PC diagnostics & optimization companion.',
      btn_ask_ai: 'Ask AI',
      insight_title: "Today's AI Insight",
      insight_default: 'Click your health report to auto-fix startup apps, background WebView load, and C: caches with one approval.',
      launcher_title: 'Quick Capsule Mode',
      launcher_desc: 'Launch Gaming, Balanced Daily Use (movies/browsing/social media), Editing, or Workstation mode in one click — auto-snapshot saved first.',
      btn_start_capsule: 'Start Capsule',
      btn_dry_run_short: 'Preview (Dry-Run)',
      cleanup_title: 'Storage & Disk Cleanup Hub',
      cleanup_sub: 'SSD health, visual disk map, cache cleanup, downloads & dev footprints in one hub — 100% reversible.',
      btn_sel_all: 'Select All',
      btn_undo_last: 'Undo Last Cleanup',
      btn_scan_c: 'Scan C: Drive',
      tab_cookies: 'Cookies & Caches (C:)',
      tab_storage: 'SSD & Disk Map',
      tab_dups: 'C: Duplicates',
      tab_downloads: 'Downloads',
      tab_devdisks: 'Dev & AI Disks',
      devdisks_title: 'Local AI & Developer Disk Footprints (Read-Only)',
      devdisks_sub: 'Inspect Ollama, HuggingFace, WSL2, npm & Docker cache sizes — never auto-deleted.',
      btn_dl_select_rec: 'Select Recommended',
      btn_refresh: 'Refresh',
      dl_safe_note: 'Selected files are never permanently deleted; they move to the Windows Recycle Bin and are logged.',
      shield_text: 'C: Drive Only • Documents Protected',
      cleanup_safe_note: 'Cleaned files are backed up to the Undo Vault — restore anytime in 1 click.',
      btn_undo: 'Undo',
      btn_clean_now: '1-Click Clean',
      dup_safe_note: 'Selected copies are never permanently deleted — moved to the Windows Recycle Bin.',
      btn_recycle_dups: 'Move to Recycle Bin',
      backup_title: 'Backup & Undo • 1-Click Recovery Center',
      backup_sub: 'Every capsule, DNS/TCP-IP tweak, and disk cleanup saves an automatic backup first — revert anything in one click.',
      backup_guide_title: 'How It Works (3-Step Recovery)',
      backup_guide_badge: '100% Reversible',
      backup_step1_t: 'Automatic Backup Created',
      backup_step1_d: 'Whenever you launch a capsule, change DNS/TCP-IP, apply a tweak, or clean C:, your prior settings are saved automatically.',
      backup_step2_t: '1-Click Settings Revert',
      backup_step2_d: 'Clicking "Revert" restores your exact previous power plan, Game DVR, DNS, startup entries, and TCP/IP registry keys.',
      backup_step3_t: 'Restore Cleaned Files Anytime',
      backup_step3_d: 'Cleaned caches can be restored from the vault in one click; recycled downloads and duplicates stay safely in Windows Recycle Bin.',
      btn_manual_snap: 'Create Snapshot',
      btn_recycle_bin: 'Open Recycle Bin',
      snap_list_title: 'System Settings Backups',
      snap_list_sub: 'Power plan, Game DVR, DNS, startup entries, and TCP/IP settings',
      undo_list_title: 'Cleaned File Vault',
      undo_list_sub: 'Restorable cache vault files and Recycle Bin audit history',
      ai_chat_title: 'Core Optimizer AI Command Hub',
      ai_local_badge: 'LOCAL NEURAL ENGINE',
      btn_send: 'Send',
      cmd_catalog_title: 'FAQ & Commands',
      tool_specs: 'Hardware',
      tool_stutter: 'Windows Error Center',
      tool_startup: 'Startup & Tasks',
      tool_storage: 'SSD & Disk Map',
      tool_findings: 'Findings',
      tool_bloat: 'Background Loads',
      tool_opt: 'Single Tweaks',
      tool_thermal: 'Thermal Monitor',
      tool_sys: 'System Integrity',
      tool_drv: 'Drivers',
      nav_home: 'Capsules',
      nav_dns: 'Smart DNS',
      nav_errors: 'Error Center',
      home_dns_title: 'Smart DNS & Network',
      home_dns_desc: 'Benchmark Cloudflare, Google, Quad9, AdGuard & OpenDNS live (ms) for your ISP & location and apply in 1 click.',
      home_err_title: 'Windows Error Center',
      home_err_desc: 'Inspect Windows Event Log crashes, GPU driver resets, SSD stalls & service errors in plain language with 1-click fixes.',
      dns_title: 'Smart DNS • Speed Benchmark & Network',
      dns_sub: 'Measure live DNS resolution latency (ms) for your location & ISP, apply in 1 click with an automatic BackupSnapshot.',
      btn_dns_flush: 'Flush DNS Cache',
      btn_dns_bench: 'Run Live Speed Test (ms)',
      dns_list_title: 'DNS Providers — Live Latency Comparison',
      dns_ready_pill: 'Ready to Test',
      dns_safe_note: 'Before every DNS change, your current adapter and IPv4 DNS are saved as a 1-click reversible BackupSnapshot.',
      btn_dns_revert_snap: 'Restore Previous DNS Snapshot',
      btn_dns_revert_auto: 'Switch to Auto (DHCP) DNS',
      netq_title: 'Connection Quality (Ping & Jitter) & Low-Latency Mode',
      netq_ready_pill: 'Ready to Test',
      btn_netq_test: 'Scan All (Ping & Bufferbloat)',
      netq_tcp_title: 'TCP/IP Low-Latency Mode (Windows Network Stack)',
      netq_safe_note: 'Before changes, all 4 registry keys (including absent-key state) are saved to a BackupSnapshot and restored identically in 1 click.',
      btn_netq_apply: 'Apply Low-Latency Mode',
      btn_netq_revert: 'Restore Default Network Settings',
      nav_cleanup: 'Storage',
      nav_backups: 'Backup & Undo',
      nav_ai: 'AI Assistant',
      nav_tools: 'Tools',
    },
  };

  const state = {
    lang: 'en',
    activeView: 'home',
    activeTool: 'specs',
    selectedLauncherCapsule: 'gaming',
    activeCapsuleId: '',
    customApps: [],
    capsules: [],
    drives: [],
    specs: null,
    scan: null,
    cleanupItems: [],
    cleanupSelected: new Set(),
    dupSelected: new Set(),
    downloadsLifecycle: [],
    downloadsSelected: new Set(),
    downloadsInitialized: false,
    dnsStatus: null,
    dnsBenchmark: null,
    dnsBenchmarking: false,
    netLatencyStatus: null,
    netQualityDiag: null,
    netQualityTesting: false,
    netQualityTargetIp: '1.1.1.1',
    qhSelected: new Set(['cache', 'duplicates', 'performance', 'bloat', 'drivers_sys']),
    completedGoals: new Set(),
    backups: { snapshots: [], cleanup_backups: [], recycle_logs: [] },
    isScanning: false,
    wasScanning: false,
    guardEnabled: true,
    autoCapsule: {
      enabled: true,
      mode: 'suggest',
      revert_enabled: true,
      cooldown_sec: 60,
      active_snapshot_id: '',
      trigger_app: '',
      triggered_capsule_id: '',
    },
    seenAlertIds: new Set(),
    motionPaused: false,
    cpuHistory: [14, 18, 22, 19, 25, 21, 17, 24],
    diskHistory: [42, 48, 55, 50, 62, 58, 66, 70],
    liveCpuPct: 12,
    liveRamPct: 36,
    liveDiskPct: 24,
    liveDiskText: '—',
    liveGpuTemp: null,
    liveGpuPower: null,
    themeMode: 'good',
    themePreviewOverride: null, // null (auto live) | 'good' | 'medium' | 'bad'
    chatSeeded: false,
    lastCapsuleDelta: null,
  };

  const $ = (sel) => document.querySelector(sel);
  const $$ = (sel) => Array.from(document.querySelectorAll(sel));
  const tr = (t, e) => (state.lang === 'en' ? e : t);
  const ci = (name, cls = '') => (window.ci ? window.ci(name, cls) : '');
  const capsuleIcon = (cid, cls = '') => (window.capsuleIcon ? window.capsuleIcon(cid, cls) : '');
  const quickHealthIcon = (catId, cls = '') => (window.quickHealthIcon ? window.quickHealthIcon(catId, cls) : '');
  const stripLeadingIcon = (s) =>
    String(s || '').replace(/^[\u{1F300}-\u{1FAFF}\u2600-\u27BF\uFE0F✦◫↺◈⚙◎◐⛨⟳⏸❐▾▶⬇🏆🥈⚡🌐🎮🌿🎬💻🧩🤖🗑👁🛡🧹📅🔗⚠]+\s*/u, '');

  async function apiGet(path) {
    const res = await fetch(path, { headers: { 'X-CoreOptimizer-Token': TOKEN } });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    return res.json();
  }

  async function apiPost(path, body = {}) {
    const res = await fetch(path, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json', 'X-CoreOptimizer-Token': TOKEN },
      body: JSON.stringify(body),
    });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    return res.json();
  }

  function toast(msg, kind = 'info') {
    const stack = $('#toastStack');
    const el = document.createElement('div');
    el.className = `toast ${kind}`;
    el.textContent = msg;
    stack.appendChild(el);
    setTimeout(() => {
      el.style.opacity = '0';
      el.style.transform = 'translateY(-6px)';
      el.style.transition = 'opacity 0.25s, transform 0.25s';
      setTimeout(() => el.remove(), 260);
    }, 4200);
  }

  function syncGuardButton() {
    const btn = $('#guardToggleBtn');
    const txt = $('#guardToggleText');
    if (!btn || !txt) return;
    btn.classList.toggle('active', !!state.guardEnabled);
    txt.textContent = state.guardEnabled ? tr('Canlı Koruma', 'Live Guard') : tr('Koruma Kapalı', 'Guard Paused');
  }

  function showAnomalyPopup(alert) {
    const stack = $('#anomalyAlertStack');
    if (!stack || !alert || !alert.alert_id) return;
    // Maksimum 3 eşzamanlı kart göster
    while (stack.children.length >= 3) {
      stack.firstElementChild.remove();
    }
    const card = document.createElement('article');
    card.className = `anomaly-popup severity-${alert.severity === 'critical' ? 'critical' : 'warn'}`;
    card.dataset.alertId = alert.alert_id;
    const badgeHtml = alert.metric_badge ? `<span class="anomaly-badge">${escHtml(alert.metric_badge)}</span>` : '';
    const fixLabel =
      (alert.action_hint || '').startsWith('run_capsule:')
        ? `${ci('sparkle')} ${tr('Kapsülü Başlat', 'Start Capsule')}`
        : alert.action_hint === 'open_tool:thermal'
          ? `${ci('thermometer')} ${tr('Isı & Fanı Aç', 'Open Thermal')}`
          : alert.action_hint === 'nav:cleanup'
            ? `${ci('disk')} ${tr('Disk Temizle', 'Disk Cleanup')}`
            : alert.action_hint === 'nav:backups'
              ? `${ci('history')} ${tr('Yedekleri Gör', 'View Backups')}`
              : `${ci('sparkle')} ${tr('AI ile Çöz', 'Fix with AI')}`;
    card.innerHTML = `
      <div class="anomaly-head">
        <span class="anomaly-beacon" aria-hidden="true"></span>
        <div class="anomaly-title">${escHtml(stripLeadingIcon(alert.title))}</div>
        ${badgeHtml}
        <button type="button" class="anomaly-close" data-anomaly-dismiss="${escHtml(alert.alert_id)}" aria-label="Kapat">${ci('close')}</button>
      </div>
      <div class="anomaly-msg">${escHtml(alert.message)}</div>
      <div class="anomaly-foot">
        <span class="anomaly-time">${ci('alert')} ${escHtml(alert.timestamp || '')} • Core Optimizer</span>
        <div class="anomaly-actions">
          <button type="button" class="anomaly-btn-fix" data-anomaly-fix="${escHtml(alert.action_hint || 'open_health_modal')}" data-alert-id="${escHtml(alert.alert_id)}">${fixLabel}</button>
          <button type="button" class="anomaly-btn-ok" data-anomaly-dismiss="${escHtml(alert.alert_id)}">${tr('Anladım', 'Dismiss')}</button>
        </div>
      </div>`;
    stack.appendChild(card);

    let hover = false;
    card.addEventListener('mouseenter', () => { hover = true; });
    card.addEventListener('mouseleave', () => { hover = false; });

    const scheduleClose = () => {
      setTimeout(() => {
        if (!card.isConnected) return;
        if (hover) { scheduleClose(); return; }
        card.classList.add('closing');
        setTimeout(() => card.remove(), 260);
      }, 16000);
    };
    scheduleClose();
  }

  function processIncomingAnomalies(list, isBootstrap = false) {
    if (!Array.isArray(list)) return;
    // Süresi dolmuş / kapatılmış uyarıları DOM'dan temizle (oyundan çıkınca eski öneri görünmesin)
    const stack = $('#anomalyAlertStack');
    if (stack) {
      const activeIds = new Set(list.map((a) => a && a.alert_id).filter(Boolean));
      Array.from(stack.children).forEach((el) => {
        const aid = el.dataset && el.dataset.alertId;
        if (aid && !activeIds.has(aid)) el.remove();
      });
    }
    if (!list.length) return;
    const nowSec = Date.now() / 1000;
    // En eskiden en yeniye sırala ki en yeni en altta çıksın
    const ordered = [...list].reverse();
    for (const al of ordered) {
      if (!al || !al.alert_id || state.seenAlertIds.has(al.alert_id)) continue;
      state.seenAlertIds.add(al.alert_id);
      // Windows sağ alt Gizli Simgeler tepsisinden zaten gösterildiyse pencere içinde tekrar açma
      if (al.os_notified) continue;
      if (isBootstrap && al.created_ts && (nowSec - al.created_ts) > 25) {
        continue;
      }
      showAnomalyPopup(al);
    }
  }

  function escHtml(s) {
    return String(s ?? '')
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;');
  }

  function updateGreeting() {
    const hr = new Date().getHours();
    let g;
    if (hr >= 5 && hr < 12) g = tr('İyi Sabahlar,', 'Good Morning,');
    else if (hr >= 12 && hr < 17) g = tr('İyi Günler,', 'Good Afternoon,');
    else if (hr >= 17 && hr < 22) g = tr('İyi Akşamlar,', 'Good Evening,');
    else g = tr('İyi Geceler,', 'Good Night,');
    const el = $('#greetingLine');
    if (el && el.textContent !== g) el.textContent = g;
  }

  function applyI18n() {
    document.documentElement.lang = state.lang;
    const dict = I18N[state.lang] || I18N.en;
    $$('[data-i18n]').forEach((el) => {
      const k = el.getAttribute('data-i18n');
      if (dict[k]) el.textContent = dict[k];
    });
    $$('.lang-btn').forEach((b) => b.classList.toggle('active', b.dataset.lang === state.lang));
    updateGreeting();
    syncGuardButton();
    const mTxt = $('#motionToggleTxt');
    if (mTxt) {
      mTxt.textContent = state.motionPaused ? tr('Devam Et', 'Resume') : tr('Duraklat', 'Pause');
    }
    $('#aiChatInput').placeholder = tr(
      "Herhangi bir özellik, uygulama veya sorun sor (örn: 'EcoQoS işlemci ömrünü kısaltır mı?', 'AcPowerNotification nedir?', '/gaming')...",
      "Ask about any feature, startup app, or PC issue (e.g. 'Does EcoQoS hurt CPU?', 'What is hiberfil.sys?', '/gaming')..."
    );
    const titlePairs = [
      ['#guardToggleBtn', tr('Canlı Anomali Korumasını Aç / Kapat', 'Toggle Live Anomaly Guard')],
      ['#themePreviewSwitch', tr('Tema Önizleme (Canlı / İyi / Orta / Kritik)', 'Theme Preview (Auto / Good / Moderate / Critical)')],
      ['[data-theme-preview="auto"]', tr('Canlı Sistem Durumu (Otomatik)', 'Live System State (Auto)')],
      ['[data-theme-preview="good"]', tr('İyi Durum Önizlemesi (Yeşil Tema)', 'Optimal State Preview (Green Theme)')],
      ['[data-theme-preview="medium"]', tr('Orta Düzey Önizlemesi (Turuncu Tema)', 'Moderate State Preview (Orange Theme)')],
      ['[data-theme-preview="bad"]', tr('Kritik Düzey Önizlemesi (Kırmızı Tema)', 'Critical State Preview (Red Theme)')],
      ['#guardTestBtn', tr('Sağ Alt Anomali Uyarısını Test Et', 'Test Bottom-Right Anomaly Alert')],
      ['#motionToggleBtn', tr('Animasyonları Duraklat / Oynat', 'Pause / Play Animations')],
      ['#hubRefreshBtn', tr('Yeniden Tara', 'Rescan')],
      ['#autoCapCooldownSel', tr('Bekleme süresi (Cooldown)', 'Cooldown')],
      ['.rail-item[data-run-capsule="gaming"]', tr('Oyun Kapsülü (FPS & Düşük Gecikme)', 'Gaming Capsule (FPS & Low Latency)')],
      ['.rail-item[data-run-capsule="balanced"]', tr('Dengeli / Günlük Kullanım (Film, Tarayıcı, Sosyal Medya)', 'Balanced / Daily Use (Movies, Browsing, Social Media)')],
      ['.rail-item[data-run-capsule="editing"]', tr('Kurgu & Tasarım Kapsülü', 'Editing & Design Capsule')],
      ['.rail-item[data-run-capsule="workstation"]', tr('İş İstasyonu Kapsülü', 'Workstation Capsule')],
      ['#railCustomBtn', tr('Özel Uygulamalar Kapsülü', 'Custom Apps Capsule')],
      ['.mc-pill[data-pick-cap="gaming"]', tr('Oyun', 'Gaming')],
      ['.mc-pill[data-pick-cap="balanced"]', tr('Dengeli / Günlük Kullanım', 'Balanced / Daily Use')],
      ['.mc-pill[data-pick-cap="editing"]', tr('Kurgu', 'Editing')],
      ['.mc-pill[data-pick-cap="workstation"]', tr('İş İstasyonu', 'Workstation')],
    ];
    for (const [sel, ttl] of titlePairs) {
      const node = $(sel);
      if (node) node.title = ttl;
    }
    updateGreeting();
    renderAll();
    if (state.geminiConfig && typeof syncAiEngineBadge === 'function') {
      syncAiEngineBadge(state.geminiConfig);
    }
  }

  // ==================== UNIFIED GLOBAL SYSTEM-HEALTH THEME ====================
  const THEME_STOPS = {
    good: {
      wg0: '#10b981', wg1: '#bef264',
      rg0: '#10b981', rg1: '#84cc16', rg2: '#d9f99d',
      ba0: 'rgba(132,204,22,0.52)', ba1: 'rgba(34,197,94,0.20)', ba2: 'rgba(34,197,94,0)',
      starA: '132,204,22', starB: '74,222,128',
    },
    medium: {
      wg0: '#ea580c', wg1: '#fde047',
      rg0: '#ea580c', rg1: '#f97316', rg2: '#fdba74',
      ba0: 'rgba(249,115,22,0.52)', ba1: 'rgba(245,158,11,0.22)', ba2: 'rgba(245,158,11,0)',
      starA: '249,115,22', starB: '251,191,36',
    },
    bad: {
      wg0: '#b91c1c', wg1: '#fda4af',
      rg0: '#b91c1c', rg1: '#ef4444', rg2: '#fca5a5',
      ba0: 'rgba(239,68,68,0.55)', ba1: 'rgba(244,63,94,0.22)', ba2: 'rgba(244,63,94,0)',
      starA: '239,68,68', starB: '251,113,133',
    },
  };

  function getEffectiveHealthScore(fallback = null) {
    if (state.themePreviewOverride === 'bad') return 34;
    if (state.themePreviewOverride === 'medium') return 64;
    if (state.themePreviewOverride === 'good') return 94;
    if (state.scan && state.scan.health_score != null) return Number(state.scan.health_score);
    return fallback;
  }

  function syncOpenModalsHealth() {
    const score = getEffectiveHealthScore(null);
    const aiScoreEl = $('#aiModalScore');
    if (aiScoreEl && $('#aiModal')?.open) {
      aiScoreEl.textContent = score != null ? tr(`%${score} SAĞLIK`, `${score}% HEALTH`) : 'AI';
    }
    if ($('#focusGoalsModal')?.open) {
      renderFocusGoalsModal();
    }
  }

  function computeGlobalHealthMode() {
    if (state.themePreviewOverride === 'bad') {
      return { mode: 'bad', speedMult: 1.55, health: 34, label: tr('KRİTİK (DEMO)', 'CRITICAL (DEMO)') };
    }
    if (state.themePreviewOverride === 'medium') {
      return { mode: 'medium', speedMult: 1.2, health: 64, label: tr('ORTA (DEMO)', 'MODERATE (DEMO)') };
    }
    if (state.themePreviewOverride === 'good') {
      return { mode: 'good', speedMult: 0.92, health: 94, label: tr('İYİ (DEMO)', 'OPTIMAL (DEMO)') };
    }

    const cpu = Number(state.liveCpuPct || 0);
    const ram = Number(state.liveRamPct || 0);
    const gpuT = state.liveGpuTemp;
    const health = getEffectiveHealthScore(85);
    const hasCritical = document.querySelectorAll('#anomalyAlertStack .severity-critical').length > 0;

    if (hasCritical || health < 55 || cpu >= 80 || ram >= 88 || (gpuT != null && gpuT >= 80)) {
      return { mode: 'bad', speedMult: 1.55, health, label: tr('KÖTÜ', 'CRITICAL') };
    }
    if (health < 75 || cpu >= 52 || ram >= 76 || (gpuT != null && gpuT >= 68)) {
      return { mode: 'medium', speedMult: 1.2, health, label: tr('ORTA', 'MODERATE') };
    }
    return { mode: 'good', speedMult: 0.92, health, label: tr('İYİ', 'OPTIMAL') };
  }

  function previewSystemTheme(mode = null) {
    const order = ['auto', 'medium', 'bad', 'good'];
    let target = mode;
    if (!target) {
      const cur = state.themePreviewOverride || 'auto';
      target = order[(order.indexOf(cur) + 1) % order.length];
    }
    state.themePreviewOverride = target === 'auto' ? null : (THEME_STOPS[target] ? target : null);
    const hs = getHealthState();
    applyGlobalTheme(hs.mode);
    $$('[data-theme-preview]').forEach((b) => {
      const val = b.dataset.themePreview;
      b.classList.toggle('active', (state.themePreviewOverride || 'auto') === val);
    });
    renderHome();
    syncOpenModalsHealth();
    if (state.themePreviewOverride === 'medium') {
      toast(tr('Orta Düzey (Turuncu) tema önizlemesi aktif — Canlı moda dönmek için "Oto" seçin.', 'Moderate (Orange) theme preview active — click "Auto" for live mode.'), 'info');
    } else if (state.themePreviewOverride === 'bad') {
      toast(tr('Kritik Düzey (Kırmızı) tema önizlemesi aktif — Canlı moda dönmek için "Oto" seçin.', 'Critical (Red) theme preview active — click "Auto" for live mode.'), 'warn');
    } else if (state.themePreviewOverride === 'good') {
      toast(tr('İyi Düzey (Yeşil) tema önizlemesi aktif — Canlı moda dönmek için "Oto" seçin.', 'Optimal (Green) theme preview active — click "Auto" for live mode.'), 'ok');
    } else {
      toast(tr('Canlı otomatik sistem temasına dönüldü.', 'Returned to live automatic system theme.'), 'ok');
    }
    return hs;
  }
  window.previewSystemTheme = previewSystemTheme;

  function applyGlobalTheme(mode) {
    const next = THEME_STOPS[mode] ? mode : 'good';
    if (state.themeMode === next && document.documentElement.dataset.theme === next) return;
    state.themeMode = next;
    document.documentElement.dataset.theme = next;
    window.__redrawCosmicBg?.();
    const t = THEME_STOPS[next];
    const setStop = (id, col) => { const el = $(`#${id}`); if (el) el.setAttribute('stop-color', col); };
    setStop('wg1Stop0', t.wg0);
    setStop('wg1Stop1', t.wg1);
    setStop('rgStop0', t.rg0);
    setStop('rgStop1', t.rg1);
    setStop('rgStop2', t.rg2);
    setStop('baStop0', t.ba0);
    setStop('baStop1', t.ba1);
    setStop('baStop2', t.ba2);
  }

  // ==================== ULTRA-LOW-GPU COSMIC STARFIELD & ENERGY FLOW ====================
  let bgRaf = null;
  let orbRaf = null;
  state.windowFocused = typeof document !== 'undefined' ? document.hasFocus() : true;

  function initCosmicCanvas() {
    const bg = $('#cosmicBg');
    if (!bg) return;
    const ctx = bg.getContext('2d');
    if (!ctx) return;
    const stars = Array.from({ length: 85 }, () => ({
      x: Math.random(),
      y: Math.random(),
      r: Math.random() * 1.5 + 0.45,
      alpha: 0.25 + Math.random() * 0.55,
      alt: Math.random() > 0.5,
    }));

    function drawStaticBg() {
      ctx.clearRect(0, 0, bg.width, bg.height);
      const pal = THEME_STOPS[state.themeMode || 'good'] || THEME_STOPS.good;
      for (const s of stars) {
        ctx.beginPath();
        ctx.arc(s.x * bg.width, s.y * bg.height, s.r, 0, Math.PI * 2);
        ctx.fillStyle = `rgba(${s.alt ? pal.starA : pal.starB},${s.alpha.toFixed(2)})`;
        ctx.fill();
      }
    }

    function resize() {
      bg.width = window.innerWidth;
      bg.height = window.innerHeight;
      drawStaticBg();
    }
    window.__redrawCosmicBg = drawStaticBg;
    resize();
    window.addEventListener('resize', resize);
  }

  function initNeuralOrb() {
    const canvas = $('#neuralOrb');
    const stage = $('#neuralOrbStage');
    const metricsCol = $('#flowMetricsCol');
    if (!canvas || !stage) return;

    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    // 6 Core Optimizer Channels × 4 Silky Layered Filaments = 24 Low-GPU Luminous Strands
    const CHANNELS = 6;
    const STRANDS_PER_CH = 4;

    let W = 540;
    let H = 290;
    const dpr = 1;
    let cachedRowYs = null;
    let cachedColW = 150;
    let cachedSpriteMode = '';
    let cachedGradKey = '';
    let cachedStrandGrad = null;
    let cachedFeederGrad = null;
    let cachedPinchGlow = null;
    let cachedRingHalo = null;

    // Pre-baked 24x24 glowing photon sprite (eliminates 108 createRadialGradient GPU uploads/frame!)
    const photonSprite = document.createElement('canvas');
    photonSprite.width = 24;
    photonSprite.height = 24;
    const pCtx = photonSprite.getContext('2d');

    function rebuildSprite(cr, cg, cb, br, bg, bb, wr, wg, wb) {
      if (!pCtx) return;
      pCtx.clearRect(0, 0, 24, 24);
      const g = pCtx.createRadialGradient(12, 12, 0, 12, 12, 12);
      g.addColorStop(0, 'rgba(255,255,255,0.98)');
      g.addColorStop(0.32, `rgba(${wr},${wg},${wb},0.78)`);
      g.addColorStop(0.68, `rgba(${br},${bg},${bb},0.32)`);
      g.addColorStop(1, `rgba(${cr},${cg},${cb},0)`);
      pCtx.fillStyle = g;
      pCtx.fillRect(0, 0, 24, 24);
    }

    function measureChannels() {
      if (metricsCol) {
        const rows = metricsCol.querySelectorAll('.flow-metric-row');
        if (rows.length === CHANNELS) {
          cachedRowYs = Array.from(rows).map((r) => r.offsetTop + r.offsetHeight / 2);
        }
        cachedColW = metricsCol.offsetWidth || W * 0.28;
      } else {
        cachedRowYs = null;
        cachedColW = W * 0.28;
      }
    }

    function resizeFlow() {
      const rect = stage.getBoundingClientRect();
      W = Math.max(360, Math.round(rect.width || 540));
      H = Math.max(260, Math.round(rect.height || 290));
      canvas.width = W;
      canvas.height = H;
      cachedGradKey = '';
      measureChannels();
    }
    resizeFlow();
    if (typeof ResizeObserver !== 'undefined') {
      new ResizeObserver(resizeFlow).observe(stage);
    }
    window.addEventListener('resize', resizeFlow);

    const strands = [];
    for (let ch = 0; ch < CHANNELS; ch++) {
      const isTop = ch < 3;
      const rank = isTop ? (2 - ch) : (ch - 3);
      for (let s = 0; s < STRANDS_PER_CH; s++) {
        const frac = (s / (STRANDS_PER_CH - 1)) - 0.5;
        strands.push({
          ch,
          isTop,
          rank,
          frac,
          phase: ch * 1.15 + s * 0.82 + Math.random() * 1.2,
          speed: 0.85 + Math.random() * 0.55,
          amp: 6 + rank * 4 + Math.random() * 5,
          width: s % 2 === 0 ? 1.3 : 0.85,
          pinchOffset: frac * 16 + (isTop ? -3 : 3) * (rank * 0.45),
        });
      }
    }

    // 32 Crisp Travelling Energy Photons stamped via pre-baked sprite (0 per-frame GPU allocations!)
    const PHOTON_COUNT = 32;
    const photons = Array.from({ length: PHOTON_COUNT }, (_, idx) => {
      const st = strands[idx % strands.length];
      return {
        strand: st,
        u: (idx / PHOTON_COUNT + Math.random() * 0.08) % 1,
        speed: 0.22 + Math.random() * 0.14,
        size: 1.5 + Math.random() * 1.0,
      };
    });

    // Strict 3-State System Health Color Palettes: Good (Green), Medium (Orange), Bad (Red)
    const PALETTES = {
      good: {
        r: 132, g: 204, b: 22,     // Neon Lime-Green (#84cc16)
        br: 190, bg: 242, bb: 100, // Bright Lime (#bef264)
        cr: 240, cg: 253, cb: 212, // White-Green Plasma Core
      },
      medium: {
        r: 249, g: 115, b: 22,     // Vivid Orange (#f97316)
        br: 253, bg: 186, bb: 116, // Warm Amber-Orange (#fdba74)
        cr: 255, cg: 243, cb: 224, // Bright Warm Core
      },
      bad: {
        r: 239, g: 68, b: 68,      // Intense Crimson Red (#ef4444)
        br: 252, bg: 165, bb: 165, // Bright Rose-Red (#fca5a5)
        cr: 255, cg: 232, cb: 236, // Hot Plasma Core
      },
    };

    const cur = { ...PALETTES.good };

    function evalSystemState() {
      return computeGlobalHealthMode();
    }

    function cubicPt(t, p0x, p0y, p1x, p1y, p2x, p2y, p3x, p3y) {
      const mt = 1 - t;
      const mt2 = mt * mt, t2 = t * t;
      const a = mt2 * mt, b = 3 * mt2 * t, c = 3 * mt * t2, d = t2 * t;
      return [a * p0x + b * p1x + c * p2x + d * p3x, a * p0y + b * p1y + c * p2y + d * p3y];
    }

    let lastDomSync = 0;
    let lastMode = '';
    function syncHudOverlay(sys) {
      if (sys.mode !== lastMode) {
        lastMode = sys.mode;
        stage.classList.remove('state-good', 'state-medium', 'state-bad');
        stage.classList.add(`state-${sys.mode}`);
        applyGlobalTheme(sys.mode);
      }
      const cpuEl = $('#flowCpuVal');
      const ramEl = $('#flowRamVal');
      const diskEl = $('#flowDiskVal');
      const tempEl = $('#flowTempVal');
      const goalsEl = $('#flowGoalsVal');
      const guardEl = $('#flowGuardVal');
      const scoreEl = $('#flowHealthPct');
      const stateEl = $('#flowHealthStateTxt');

      if (cpuEl) cpuEl.textContent = `%${Math.round(state.liveCpuPct || 0)}`;
      if (ramEl) ramEl.textContent = `%${Math.round(state.liveRamPct || 0)}`;
      if (diskEl) {
        if (state.liveDiskText && state.liveDiskText !== '—') {
          const left = state.liveDiskText.split('/')[0].trim();
          diskEl.textContent = /gb|tb|mb/i.test(left) ? left : `${left} GB`;
        } else {
          diskEl.textContent = `%${Math.round(state.liveDiskPct || 0)}`;
        }
      }
      if (tempEl) {
        tempEl.textContent = state.liveGpuTemp != null
          ? `${Math.round(state.liveGpuTemp)} °C`
          : `~${Math.round(36 + (state.liveCpuPct || 10) * 0.42)} °C`;
      }
      if (goalsEl) {
        const cats = state.scan ? (state.scan.quick_health || []) : [];
        if (!cats.length) {
          goalsEl.textContent = '—';
        } else {
          const pending = cats.filter((c) => !(c.severity === 'clean' || c.status_level === 'ok' || state.completedGoals.has(c.cat_id))).length;
          goalsEl.textContent = pending === 0
            ? tr('Sorun Yok', 'All Clear')
            : tr(`${pending} Öneri`, `${pending} Item`);
        }
      }
      if (guardEl) {
        guardEl.textContent = state.guardEnabled ? tr('AKTİF', 'ACTIVE') : tr('KAPALI', 'OFF');
      }
      if (scoreEl) {
        scoreEl.textContent = state.scan ? `%${Math.round(sys.health)}` : '—';
      }
      if (stateEl) {
        stateEl.textContent = sys.label;
      }
    }

    let simT = 0;
    let lastTs = performance.now();
    let lastPaintTs = 0;
    let paintedOnce = false;

    function getChannelYs() {
      if (cachedRowYs && cachedRowYs.length === CHANNELS) {
        return cachedRowYs;
      }
      const pad = 28;
      const step = (H - pad * 2) / (CHANNELS - 1);
      return Array.from({ length: CHANNELS }, (_, i) => pad + i * step);
    }

    function drawFrame(now) {
      orbRaf = requestAnimationFrame(drawFrame);
      if (document.hidden || state.activeView !== 'home') return;
      // Pause canvas completely when window is unfocused or motion paused (0% GPU in background!)
      const idlePaused = !state.windowFocused || state.motionPaused;
      if (idlePaused && paintedOnce && lastMode === (state.themeMode || 'good')) return;
      // Smooth 20 FPS cap (50ms) for ultra-low GPU footprint
      if (paintedOnce && now - lastPaintTs < 50) return;
      lastPaintTs = now;

      const dt = Math.min(0.08, (now - lastTs) / 1000);
      lastTs = now;

      const sys = evalSystemState();
      const target = PALETTES[sys.mode] || PALETTES.good;

      const kLerp = Math.min(1, dt * 4.0);
      for (const key of Object.keys(cur)) {
        cur[key] += (target[key] - cur[key]) * kLerp;
      }

      if (!idlePaused) {
        simT += dt * sys.speedMult;
      }
      paintedOnce = true;

      lastDomSync += dt;
      if (lastDomSync > 0.6 || sys.mode !== lastMode) {
        lastDomSync = 0;
        syncHudOverlay(sys);
      }

      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, W, H);

      const cr = Math.round(cur.r), cg = Math.round(cur.g), cb = Math.round(cur.b);
      const br = Math.round(cur.br), bg = Math.round(cur.bg), bb = Math.round(cur.bb);
      const wr = Math.round(cur.cr), wg = Math.round(cur.cg), wb = Math.round(cur.cb);

      const rowYs = getChannelYs();
      const colW = cachedColW || W * 0.28;
      const x0 = Math.max(118, colW - 2);
      const ringCx = W * 0.805;
      const ringCy = H * 0.50;
      const ringR = Math.min(H * 0.375, W * 0.165);
      const xLeaderEnd = x0 + Math.max(18, (ringCx - ringR - x0) * 0.14);
      const pinchX = xLeaderEnd + (ringCx - ringR - xLeaderEnd) * 0.68;
      const pinchY = ringCy;

      // Rebuild cached gradients & photon sprite ONLY when theme or canvas dimensions change
      const gradKey = `${sys.mode}_${W}_${H}_${Math.round(x0)}`;
      if (cachedSpriteMode !== sys.mode) {
        cachedSpriteMode = sys.mode;
        rebuildSprite(target.r, target.g, target.b, target.br, target.bg, target.bb, target.cr, target.cg, target.cb);
      }
      if (cachedGradKey !== gradKey) {
        cachedGradKey = gradKey;
        cachedPinchGlow = ctx.createRadialGradient(pinchX, pinchY, 2, pinchX, pinchY, ringR * 0.9);
        cachedPinchGlow.addColorStop(0, `rgba(${target.cr},${target.cg},${target.cb},0.20)`);
        cachedPinchGlow.addColorStop(0.35, `rgba(${target.r},${target.g},${target.b},0.13)`);
        cachedPinchGlow.addColorStop(1, `rgba(${target.r},${target.g},${target.b},0)`);

        cachedRingHalo = ctx.createRadialGradient(ringCx, ringCy, ringR * 0.55, ringCx, ringCy, ringR * 1.45);
        cachedRingHalo.addColorStop(0, `rgba(${target.r},${target.g},${target.b},0)`);
        cachedRingHalo.addColorStop(0.68, `rgba(${target.r},${target.g},${target.b},0.12)`);
        cachedRingHalo.addColorStop(1, `rgba(${target.r},${target.g},${target.b},0)`);

        cachedFeederGrad = ctx.createLinearGradient(x0, 0, xLeaderEnd + 16, 0);
        cachedFeederGrad.addColorStop(0, `rgba(${target.r},${target.g},${target.b},0.12)`);
        cachedFeederGrad.addColorStop(0.75, `rgba(${target.br},${target.bg},${target.bb},0.48)`);
        cachedFeederGrad.addColorStop(1, `rgba(${target.r},${target.g},${target.b},0.15)`);

        cachedStrandGrad = ctx.createLinearGradient(xLeaderEnd, 0, ringCx, 0);
        cachedStrandGrad.addColorStop(0, `rgba(${target.r},${target.g},${target.b},0.16)`);
        cachedStrandGrad.addColorStop(0.35, `rgba(${target.br},${target.bg},${target.bb},0.36)`);
        cachedStrandGrad.addColorStop(0.68, `rgba(${target.cr},${target.cg},${target.cb},0.52)`);
        cachedStrandGrad.addColorStop(1, `rgba(${target.br},${target.bg},${target.bb},0.34)`);
      }

      // Ambient radial glows (pre-baked, 0 allocations/frame)
      ctx.fillStyle = cachedPinchGlow;
      ctx.beginPath();
      ctx.arc(pinchX, pinchY, ringR * 0.9, 0, Math.PI * 2);
      ctx.fill();

      ctx.fillStyle = cachedRingHalo;
      ctx.beginPath();
      ctx.arc(ringCx, ringCy, ringR * 1.45, 0, Math.PI * 2);
      ctx.fill();

      // Horizontal feeder lines (single shared gradient, 1 batched stroke!)
      ctx.strokeStyle = cachedFeederGrad;
      ctx.lineWidth = 1.1;
      ctx.beginPath();
      for (let ch = 0; ch < CHANNELS; ch++) {
        const y = rowYs[ch];
        ctx.moveTo(x0, y);
        ctx.lineTo(xLeaderEnd + 12, y);
      }
      ctx.stroke();

      ctx.fillStyle = `rgba(${wr},${wg},${wb},0.72)`;
      for (let ch = 0; ch < CHANNELS; ch++) {
        const y = rowYs[ch];
        const pulseR = 1.6 + 0.8 * (0.5 + 0.5 * Math.sin(simT * 3.0 + ch * 1.1));
        ctx.beginPath();
        ctx.arc(xLeaderEnd, y, pulseR, 0, Math.PI * 2);
        ctx.fill();
      }

      // Compute & draw 24 silky continuous Bézier strands using 1 shared gradient
      const curveCache = new Array(strands.length);
      ctx.strokeStyle = cachedStrandGrad;
      ctx.lineWidth = 1.05;
      ctx.beginPath();
      for (let i = 0; i < strands.length; i++) {
        const st = strands[i];
        const yStart = rowYs[st.ch];
        const sway1 = Math.sin(simT * st.speed + st.phase) * st.amp;
        const sway2 = Math.cos(simT * (st.speed * 0.78) + st.phase * 1.3) * (st.amp * 0.65);

        const crestDir = st.isTop ? -1 : 1;
        const crestMag = H * (0.31 + st.rank * 0.085) + st.frac * 22 + sway1;
        const cp1x = xLeaderEnd + (pinchX - xLeaderEnd) * 0.42;
        const cp1y = ringCy + crestDir * crestMag;
        const cp2x = xLeaderEnd + (pinchX - xLeaderEnd) * 0.74;
        const cp2y = pinchY + crestDir * (H * 0.09 + Math.abs(st.frac) * 16) + sway2;
        const px = pinchX + st.frac * 8;
        const py = pinchY + st.pinchOffset + sway2 * 0.35;

        const ringDir = st.isTop ? -1 : 1;
        const targetAngle = ringDir < 0 ? (-Math.PI * 0.5) : (Math.PI * 0.5);
        const endX = ringCx + Math.cos(targetAngle) * ringR;
        const endY = ringCy + Math.sin(targetAngle) * ringR;
        const rcp1x = px + (ringCx - ringR - px) * 0.55;
        const rcp1y = py + ringDir * (ringR * 0.36 + st.frac * 14);
        const rcp2x = ringCx - ringR * (0.78 - st.frac * 0.15);
        const rcp2y = endY - ringDir * (st.frac * 10);

        curveCache[i] = { x0, xLeaderEnd, yStart, cp1x, cp1y, cp2x, cp2y, px, py, rcp1x, rcp1y, rcp2x, rcp2y, endX, endY, ringDir };
        ctx.moveTo(xLeaderEnd, yStart);
        ctx.bezierCurveTo(cp1x, cp1y, cp2x, cp2y, px, py);
        ctx.bezierCurveTo(rcp1x, rcp1y, rcp2x, rcp2y, endX, endY);
      }
      ctx.stroke();

      function sampleFlowPoint(u, c) {
        if (u < 0.14) {
          const t = Math.max(0, u / 0.14);
          return [c.x0 + (c.xLeaderEnd - c.x0) * t, c.yStart, t];
        }
        if (u < 0.56) {
          const t = (u - 0.14) / 0.42;
          const [px2, py2] = cubicPt(t, c.xLeaderEnd, c.yStart, c.cp1x, c.cp1y, c.cp2x, c.cp2y, c.px, c.py);
          return [px2, py2, 1];
        }
        if (u < 0.80) {
          const t = (u - 0.56) / 0.24;
          const [px2, py2] = cubicPt(t, c.px, c.py, c.rcp1x, c.rcp1y, c.rcp2x, c.rcp2y, c.endX, c.endY);
          return [px2, py2, 1];
        }
        const t = Math.min(1, (u - 0.80) / 0.20);
        const startAng = c.ringDir < 0 ? -Math.PI * 0.5 : Math.PI * 0.5;
        const ang = startAng + (c.ringDir < 0 ? 1 : -1) * t * Math.PI * 0.98;
        return [ringCx + Math.cos(ang) * ringR, ringCy + Math.sin(ang) * ringR, 1 - t * 0.88];
      }

      // Batched photon tails + pre-baked sprite heads (ZERO gradient allocations!)
      ctx.strokeStyle = `rgba(${br},${bg},${bb},0.38)`;
      ctx.lineWidth = 1.6;
      ctx.lineCap = 'round';
      ctx.beginPath();
      const heads = [];
      for (let pIdx = 0; pIdx < PHOTON_COUNT; pIdx++) {
        const ph = photons[pIdx];
        if (!idlePaused) {
          ph.u = (ph.u + dt * ph.speed * sys.speedMult) % 1;
        }
        const c = curveCache[pIdx % strands.length];
        const [x, y, alpha] = sampleFlowPoint(ph.u, c);
        if (ph.u > 0.03) {
          const [tx, ty] = sampleFlowPoint(Math.max(0, ph.u - 0.028), c);
          ctx.moveTo(tx, ty);
          ctx.lineTo(x, y);
        }
        heads.push([x, y, ph.size * 2.8, alpha]);
      }
      ctx.stroke();

      for (const [x, y, rad, alpha] of heads) {
        ctx.globalAlpha = alpha;
        ctx.drawImage(photonSprite, x - rad, y - rad, rad * 2, rad * 2);
      }
      ctx.globalAlpha = 1;

      // Concentric Core Health Rings
      ctx.strokeStyle = `rgba(${cr},${cg},${cb},0.22)`;
      ctx.lineWidth = 1;
      ctx.beginPath();
      ctx.arc(ringCx, ringCy, ringR + 14, 0, Math.PI * 2);
      ctx.stroke();

      ctx.strokeStyle = `rgba(${cr},${cg},${cb},0.38)`;
      ctx.lineWidth = 1.8;
      ctx.beginPath();
      ctx.arc(ringCx, ringCy, ringR, 0, Math.PI * 2);
      ctx.stroke();

      ctx.strokeStyle = `rgba(${br},${bg},${bb},0.28)`;
      ctx.lineWidth = 1;
      ctx.beginPath();
      ctx.arc(ringCx, ringCy, ringR - 9, 0, Math.PI * 2);
      ctx.stroke();

      // 2 Orbiting Plasma Arcs + pre-baked glowing tip sprites
      ctx.strokeStyle = `rgba(${wr},${wg},${wb},0.78)`;
      ctx.lineWidth = 2.4;
      for (let aIdx = 0; aIdx < 2; aIdx++) {
        const startA = simT * 0.95 + aIdx * Math.PI;
        const span = 1.35;
        ctx.beginPath();
        ctx.arc(ringCx, ringCy, ringR, startA, startA + span);
        ctx.stroke();
        const tipX = ringCx + Math.cos(startA + span) * ringR;
        const tipY = ringCy + Math.sin(startA + span) * ringR;
        ctx.drawImage(photonSprite, tipX - 9, tipY - 9, 18, 18);
      }

      // 12 o'clock & 6 o'clock Anchor Starbursts
      for (const anchorY of [ringCy - ringR, ringCy + ringR]) {
        ctx.drawImage(photonSprite, ringCx - 8, anchorY - 8, 16, 16);
      }
    }

    orbRaf = requestAnimationFrame(drawFrame);
  }

  // ==================== GPU THREE.JS MORPHING AI MODEL ORB (ZERO CPU OVERHEAD) ====================
  function initAiOrbThree() {
    const canvas = $('#aiOrbCanvas');
    if (!canvas || typeof window.THREE === 'undefined') return;
    const THREE = window.THREE;

    let renderer;
    try {
      renderer = new THREE.WebGLRenderer({
        canvas,
        alpha: true,
        antialias: true,
        powerPreference: 'low-power',
      });
    } catch (_) {
      return;
    }

    const size = 112;
    const dpr = 1;
    renderer.setPixelRatio(dpr);
    renderer.setSize(size, size, false);
    renderer.setClearColor(0x000000, 0);

    const scene = new THREE.Scene();
    const camera = new THREE.PerspectiveCamera(38, 1, 0.1, 20);
    camera.position.set(0, 0, 3.65);

    // Lightweight spherical dot-matrix geometry (~704 vertices instead of 5,888)
    const geo = new THREE.SphereGeometry(1.0, 32, 22);

    const AI_ORB_THEMES = {
      good: {
        low: new THREE.Color('#059669'),  // Rich Emerald base fold
        mid: new THREE.Color('#4ade80'),  // Vivid Neon Green body
        hi: new THREE.Color('#ecfccb'),   // Crisp Lime-White luminous crest
      },
      medium: {
        low: new THREE.Color('#c2410c'),  // Deep Amber-Rust fold
        mid: new THREE.Color('#f97316'),  // Bright Vivid Orange body
        hi: new THREE.Color('#fef08a'),   // Warm Gold-White crest
      },
      bad: {
        low: new THREE.Color('#9f1239'),  // Deep Crimson fold
        mid: new THREE.Color('#ef4444'),  // Plasma Red body
        hi: new THREE.Color('#ffe4e6'),   // Rose-White crest
      },
    };

    const uniforms = {
      uTime: { value: 0 },
      uPixelRatio: { value: dpr },
      uColorLow: { value: AI_ORB_THEMES.good.low.clone() },
      uColorMid: { value: AI_ORB_THEMES.good.mid.clone() },
      uColorHi: { value: AI_ORB_THEMES.good.hi.clone() },
    };

    // 100% GPU Vertex + Fragment Shaders — 0% CPU per-frame vertex loops!
    const vertexShader = `
      uniform float uTime;
      uniform float uPixelRatio;
      varying float vWave;
      varying float vRim;
      varying float vGrad;

      void main() {
        vec3 p = normalize(position);
        float t = uTime;

        // Multi-octave organic fluid cloth ripples matching reference AI orb
        float w1 = sin(p.x * 2.6 + t * 1.15) * cos(p.y * 2.4 - t * 0.92) * sin(p.z * 2.5 + t * 0.78);
        float w2 = sin((p.x * 1.7 + p.y * 2.1) * 2.1 - t * 1.45) * cos((p.y * 1.9 - p.z * 1.6) * 2.0 + t * 1.1);
        float w3 = cos(p.z * 4.8 - t * 1.75 + p.x * 2.2) * 0.35;
        float disp = (w1 * 0.22 + w2 * 0.14 + w3 * 0.08);

        vec3 displaced = position * (1.0 + disp);
        vec4 mvPosition = modelViewMatrix * vec4(displaced, 1.0);
        gl_Position = projectionMatrix * mvPosition;

        // Crisp perspective-scaled micro-dot size
        float ridgeBoost = smoothstep(-0.18, 0.28, disp);
        gl_PointSize = (2.15 + ridgeBoost * 1.25) * uPixelRatio * (3.4 / -mvPosition.z);

        // View-space Fresnel rim for luminous folded silhouette ridges
        vec3 vNorm = normalize(normalMatrix * normalize(displaced));
        vec3 vDir = normalize(-mvPosition.xyz);
        vRim = pow(1.0 - max(dot(vNorm, vDir), 0.0), 1.65);
        vWave = clamp((disp + 0.28) / 0.56, 0.0, 1.0);
        vGrad = clamp(p.y * 0.5 + 0.5, 0.0, 1.0);
      }
    `;

    const fragmentShader = `
      uniform vec3 uColorLow;
      uniform vec3 uColorMid;
      uniform vec3 uColorHi;
      varying float vWave;
      varying float vRim;
      varying float vGrad;

      void main() {
        vec2 uv = gl_PointCoord - vec2(0.5);
        float d = length(uv);
        if (d > 0.5) discard;

        float softDot = smoothstep(0.5, 0.12, d);
        vec3 baseCol = mix(uColorLow, uColorMid, clamp(vGrad * 0.75 + vWave * 0.35, 0.0, 1.0));
        vec3 col = mix(baseCol, uColorHi, clamp(vWave * 0.62 + vRim * 0.55, 0.0, 1.0));
        float alpha = softDot * (0.48 + 0.48 * vRim + 0.22 * vWave);
        gl_FragColor = vec4(col, clamp(alpha, 0.0, 0.96));
      }
    `;

    const mat = new THREE.ShaderMaterial({
      uniforms,
      vertexShader,
      fragmentShader,
      transparent: true,
      depthWrite: false,
      blending: THREE.AdditiveBlending,
    });

    const aiOrbPoints = new THREE.Points(geo, mat);
    scene.add(aiOrbPoints);

    let orbVisible = false;
    if (typeof IntersectionObserver !== 'undefined') {
      const io = new IntersectionObserver((entries) => {
        orbVisible = entries.some((e) => e.isIntersecting);
      }, { threshold: 0.05 });
      io.observe(canvas);
    }

    let lastTs = performance.now();
    let lastRenderTs = 0;
    let renderedPaused = false;
    function renderAiOrb(now) {
      requestAnimationFrame(renderAiOrb);
      // Arka planda, odaksız pencerede, farklı sekmede veya ekran dışındayken %0 GPU
      if (document.hidden || !state.windowFocused || state.activeView !== 'home' || !orbVisible) return;
      if (state.motionPaused && renderedPaused) return;
      if (now - lastRenderTs < 50) return;
      lastRenderTs = now;

      const dt = Math.min(0.06, (now - lastTs) / 1000);
      lastTs = now;

      if (!state.motionPaused) {
        uniforms.uTime.value += dt * 1.15;
        aiOrbPoints.rotation.y += dt * 0.24;
        aiOrbPoints.rotation.x = Math.sin(uniforms.uTime.value * 0.35) * 0.28;
        renderedPaused = false;
      } else {
        renderedPaused = true;
      }

      // Smooth GPU uniform color sync with unified Green / Orange / Red app theme
      const pal = AI_ORB_THEMES[state.themeMode] || AI_ORB_THEMES.good;
      const k = Math.min(1, dt * 3.0);
      uniforms.uColorLow.value.lerp(pal.low, k);
      uniforms.uColorMid.value.lerp(pal.mid, k);
      uniforms.uColorHi.value.lerp(pal.hi, k);

      renderer.render(scene, camera);
    }

    requestAnimationFrame(renderAiOrb);
  }

  // ==================== RENDERING HELPERS ====================
  function renderSparkBars(containerId, values) {
    const el = $(`#${containerId}`);
    if (!el) return;
    const maxV = Math.max(...values, 100);
    el.innerHTML = values
      .map((v) => `<div class="spark-bar" style="height:${Math.max(14, Math.round((v / maxV) * 100))}%"></div>`)
      .join('');
  }

  function updateMetricsUI(metrics) {
    if (!Array.isArray(metrics)) return;
    const cpu = metrics.find((m) => m.key === 'CPU');
    const ram = metrics.find((m) => m.key === 'RAM');
    const disk = metrics.find((m) => m.key === 'Disk');

    if (cpu) {
      $('#kpiCpuVal').textContent = cpu.value;
      const pct = Math.round((cpu.ratio || 0) * 100);
      state.liveCpuPct = pct;
      state.cpuHistory.push(pct);
      if (state.cpuHistory.length > 8) state.cpuHistory.shift();
      renderSparkBars('sparkCpu', state.cpuHistory);
    }
    if (ram) {
      $('#kpiRamVal').textContent = ram.value;
      const p = Math.round((ram.ratio || 0) * 100);
      state.liveRamPct = p;
      const y2 = Math.max(6, 32 - Math.round(p * 0.24));
      $('#ramWavePath').setAttribute('d', `M0,28 Q25,${y2 + 6} 50,${y2} T95,${Math.max(5, y2 - 3)} T120,${y2 + 2}`);
    }
    if (disk) {
      const pct = Math.round((disk.ratio || 0) * 100);
      state.liveDiskPct = pct;
      if (disk.free_gb != null && disk.total_gb != null) {
        const freeStr = Number(disk.free_gb).toFixed(1);
        const totalStr = Math.round(Number(disk.total_gb));
        $('#kpiDiskVal').textContent = `${freeStr} / ${totalStr} GB`;
        state.liveDiskText = `${freeStr} GB`;
      } else {
        const m = String(disk.subtitle || '').match(/([\d.]+)\s*GB\s*(boş|free)/i);
        const tot = String(disk.value || '').split('/')[1];
        if (m) {
          $('#kpiDiskVal').textContent = tot ? `${m[1]} / ${tot.trim()}` : `${m[1]} GB`;
          state.liveDiskText = `${m[1]} GB`;
        } else {
          $('#kpiDiskVal').textContent = disk.value;
          state.liveDiskText = disk.value || '—';
        }
      }
      state.diskHistory[state.diskHistory.length - 1] = pct;
      renderSparkBars('sparkDisk', state.diskHistory);
    }
  }

  function updateRamBars(procs) {
    const wrap = $('#ramVerticalBars');
    if (!wrap || !Array.isArray(procs) || !procs.length) return;
    const maxMb = Math.max(...procs.map((p) => p.mb), 1);
    const now = new Date().toTimeString().slice(0, 8);
    $('#ramLiveClock').textContent = `● ${tr('Canlı', 'Live')} • ${now}`;
    wrap.innerHTML = procs
      .slice(0, 5)
      .map((p) => {
        const h = Math.max(14, Math.round((p.mb / maxMb) * 100));
        const shortName = p.name.replace(/\.exe$/i, '').slice(0, 10);
        return `
          <div class="vbar-col" title="${escHtml(p.name)}: ${p.mb} MB">
            <div class="vbar-val">${Math.round(p.mb)}M</div>
            <div class="vbar-track"><div class="vbar-fill" style="height:${h}%"></div></div>
            <div class="vbar-name">${escHtml(shortName)}</div>
          </div>`;
      })
      .join('');
  }

  function renderHome() {
    const scan = state.scan;
    const score = getEffectiveHealthScore(null);

    $('#kpiHealthVal').textContent = score != null ? `${score}%` : '—';
    $('#healthRingPct').textContent = score != null ? (state.lang === 'en' ? `${score}%` : `%${score}`) : '—';

    const circ = 2 * Math.PI * 70; // ~439.8
    const offset = score != null ? circ * (1 - score / 100) : circ;
    $('#healthRingCircle').style.strokeDashoffset = offset.toFixed(1);

    $('#statCacheVal').textContent = scan ? scan.total_junk_human : '—';
    $('#statDupVal').textContent = scan ? scan.total_duplicate_human : '—';
    $('#statDlVal').textContent = scan ? scan.large_downloads_human : '—';

    // Top status pill
    const pill = $('#statusPillBtn');
    pill.classList.remove('clean', 'warning', 'critical', 'neutral');
    if (state.isScanning) {
      pill.classList.add('neutral');
      $('#statusPillText').textContent = tr('Sistem Taranıyor...', 'Scanning System...');
    } else if (scan) {
      const issues = scan.findings.filter((f) => f.action_type !== 'none' && !f.applied).length;
      if (score < 50 || !scan.defender_enabled) {
        pill.classList.add('critical');
        $('#statusPillText').textContent = tr(`Kritik Risk (%${score})`, `Critical Risk (${score}%)`);
      } else if (score >= 82 && issues <= 1) {
        pill.classList.add('clean');
        $('#statusPillText').textContent = tr(`Sistem Temiz (%${score})`, `System Clean (${score}%)`);
      } else {
        pill.classList.add('warning');
        $('#statusPillText').textContent = tr(`${issues} İyileştirme Hazır`, `${issues} Fixes Ready`);
      }
      $('#aiBannerInsight').textContent = issues > 0
        ? tr(
            `Sistem sağlık skorun %${score} — ${issues} iyileştirme alanı tespit ettim (${scan.total_junk_human} önbellek, ${scan.startup_count} başlangıç uygulaması). Hepsini otomatik ve %100 geri alınabilir şekilde çözmemi ister misin?`,
            `Your health score is ${score}% — I found ${issues} actionable improvements (${scan.total_junk_human} cache, ${scan.startup_count} startup apps). Want me to fix them automatically & reversibly?`
          )
        : tr(
            `Harika! Sistem sağlık skorun %${score} ile tertemiz. İstersen tek tıkla Gaming, Editing veya Workstation kapsülünü başlatabilirsin.`,
            `Awesome! Your PC looks healthy at ${score}%. You can launch Gaming, Editing, or Workstation capsules in one click.`
          );
      $('#todayInsightText').textContent = issues > 0
        ? tr(
            `Şu an ${issues} bulgu sistemini yavaşlatıyor. Kartın üstüne tıkla — Core Optimizer AI adım adım ne yapacağını yazsın ve onayladığında hepsini otomatik çözsün.`,
            `${issues} findings are slowing your PC down. Click here — Core Optimizer AI will explain each step and auto-fix everything upon your approval.`
          )
        : tr('Sistem dengeli! Düzenli C: Disk Temizleme ile hızını koruyabilirsin.', 'System balanced! Keep it fast with periodic C: Disk Cleanup.');
    }

    // Quick Health 5 Categories + Live System Status Summary
    const isGoalDone = (c) => c.severity === 'clean' || c.status_level === 'ok' || state.completedGoals.has(c.cat_id);
    const qhList = $('#quickHealthList');
    const cats = scan ? (scan.quick_health || []) : [];
    const doneCount = cats.filter((c) => isGoalDone(c)).length;
    const totalGoals = cats.length || 5;
    const pendingCount = cats.length ? Math.max(0, totalGoals - doneCount) : 0;
    $('#focusRatioText').textContent = !cats.length
      ? tr('Taranıyor...', 'Scanning...')
      : (pendingCount === 0
        ? tr('Sorun Yok', 'All Clear')
        : tr(`${pendingCount} Öneri Var`, `${pendingCount} Suggestions`));
    $('#focusProgressBar').style.width = !cats.length
      ? '30%'
      : `${Math.max(doneCount > 0 ? 18 : 10, Math.round((doneCount / totalGoals) * 100))}%`;
    if (cats.length) {
      $('#focusSubText').textContent = pendingCount === 0
        ? tr('Tüm temel sistem kontrolleri normal — ek bakım gerekmiyor.', 'All core system checks look healthy — no maintenance needed.')
        : tr(`${pendingCount} alanda iyileştirme fırsatı tespit edildi — tıklayıp önizle ve seçerek uygula.`, `${pendingCount} area(s) can be improved — click to review and apply selectively.`);
    }

    if (!cats.length) {
      qhList.innerHTML = `<div class="task-row"><div class="task-copy"><div class="task-title">${tr('Canlı sağlık taraması yürütülüyor...', 'Running live health check...')}</div></div></div>`;
    } else {
      qhList.innerHTML = cats
        .map((c) => {
          const isDone = isGoalDone(c);
          const checked = state.qhSelected.has(c.cat_id) ? 'checked' : '';
          const badgeCls = isDone ? 'ok' : (c.severity === 'warn' || c.status_level === 'critical' ? 'warn' : 'cyan');
          const badgeTxt = isDone ? tr('Tamam', 'Done') : (c.status_text || c.metric_text || tr('Kontrol', 'Check'));
          const detailTxt = c.detail_text || c.summary || '';
          return `
            <label class="task-row">
              <input type="checkbox" class="neon-check qh-check" data-qh-id="${escHtml(c.cat_id)}" ${checked}>
              <div class="task-copy">
                <div class="task-title">${quickHealthIcon(c.cat_id)} <span>${escHtml(c.title)}</span></div>
                <div class="task-meta">${escHtml(detailTxt)}</div>
              </div>
              <span class="badge-pill ${badgeCls}">${isDone ? `${ci('check')} ` : ''}${escHtml(badgeTxt)}</span>
            </label>`;
        })
        .join('');
    }

    // 5 Performance Capsules (with Dry-Run Preview button)
    const capList = $('#capsuleCardsList');
    capList.innerHTML = (state.capsules || [])
      .map((c) => {
        const isAct = c.capsule_id === state.activeCapsuleId;
        const btnTxt = c.capsule_id === 'custom' ? tr('Seç & Başlat', 'Pick & Run') : (isAct ? `${ci('check')} ${tr('Aktif', 'Active')}` : tr('Başlat', 'Launch'));
        const sub = c.subtitle || c.tagline || '';
        const previewArr = Array.isArray(c.highlights) ? c.highlights : (Array.isArray(c.actions_preview) ? c.actions_preview : []);
        const previewTxt = previewArr.slice(0, 2).join(' • ');
        const metaTxt = [sub, previewTxt].filter(Boolean).join(' • ');
        return `
          <div class="task-row">
            <div class="task-copy">
              <div class="task-title">${capsuleIcon(c.capsule_id)} <span>${escHtml(c.title)}</span></div>
              <div class="task-meta">${escHtml(metaTxt)}</div>
            </div>
            <div class="capsule-row-actions">
              <button type="button" class="btn-glass-pill sm-pill" data-preview-capsule="${escHtml(c.capsule_id)}" title="${tr('Sistemi değiştirmeden simüle et', 'Simulate without changing system')}">${ci('eye')} ${tr('Önizle', 'Dry-Run')}</button>
              <button type="button" class="${isAct ? 'btn-glass-pill' : 'btn-neon-primary'}" data-run-capsule="${escHtml(c.capsule_id)}">${btnTxt}</button>
            </div>
          </div>`;
      })
      .join('');

    // Findings list inside Hub
    const fList = $('#hubFindingsList');
    const findings = scan ? scan.findings : [];
    if (!findings.length) {
      fList.innerHTML = `<div class="muted sm">${tr('Tarama bekleniyor...', 'Waiting for scan...')}</div>`;
    } else {
      fList.innerHTML = findings
        .map((f) => renderFindingRow(f))
        .join('');
    }

    // Highlight active vertical rail pill
    $$('.rail-item').forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.runCapsule === state.activeCapsuleId);
    });
  }

  function renderFindingRow(f) {
    const bCls = f.impact === 'Yüksek' || f.impact === 'High' ? 'danger' : (f.impact === 'Orta' || f.impact === 'Medium' ? 'warn' : (f.impact === 'İyi' || f.impact === 'Good' ? 'ok' : 'cyan'));
    const actionBtn = f.action_type === 'none'
      ? ''
      : (f.applied
          ? `<span class="badge-pill ok">${tr('Uygulandı ✓', 'Applied ✓')}</span>`
          : `<button type="button" class="btn-neon-primary" data-apply-finding="${escHtml(f.rec_id)}">${tr('Uygula', 'Apply')}</button>`);
    return `
      <div class="task-row">
        <div class="task-copy">
          <div class="task-title"><span class="badge-pill ${bCls}">${escHtml(f.category)} • ${escHtml(f.impact)}</span> ${escHtml(f.title)}</div>
          <div class="task-meta">${escHtml(f.description)}</div>
        </div>
        ${actionBtn}
      </div>`;
  }

  // ==================== C: DISK CLEANUP VIEW ====================
  function renderCleanup() {
    const items = state.cleanupItems;
    const list = $('#cleanupItemsList');
    const activeUndo = (state.backups.cleanup_backups || []).filter((b) => !b.reverted && !b.purged);

    $('#cleanupUndoTopBtn').disabled = activeUndo.length === 0;
    $('#cleanupUndoFooterBtn').disabled = activeUndo.length === 0;
    if (activeUndo.length > 0) {
      $('#cleanupUndoTopBtn').innerHTML = `${ci('history')} ${tr('Geri Al', 'Undo')} (${escHtml(activeUndo[0].size_human)})`;
    } else {
      $('#cleanupUndoTopBtn').innerHTML = `${ci('history')} ${tr('Son Temizliği Geri Al', 'Undo Last Cleanup')}`;
    }

    if (!items.length) {
      list.innerHTML = `<div class="task-row"><div class="task-copy"><div class="task-title">${ci('check')} ${tr('C: diski tertemiz veya taranıyor...', 'C: drive spotless or scanning...')}</div></div></div>`;
    } else {
      list.innerHTML = items
        .map((it) => {
          const checked = state.cleanupSelected.has(it.item_id) ? 'checked' : '';
          const bCls = it.is_cookie ? 'warn' : (it.category.includes('Tarayıcı') || it.category.includes('Browser') ? 'cyan' : 'violet');
          return `
            <div class="task-row">
              <input type="checkbox" class="neon-check clean-check" data-clean-id="${escHtml(it.item_id)}" ${checked}>
              <div class="task-copy">
                <div class="task-title"><span class="badge-pill ${bCls}">${escHtml(it.category)}</span> ${escHtml(it.name)}</div>
                <div class="task-meta">${escHtml(it.description)} • ${escHtml(it.path)}</div>
              </div>
              <div style="text-align:right;margin-right:6px;">
                <strong>${escHtml(it.size_human)}</strong>
                <div class="muted sm">${it.file_count.toLocaleString()} ${tr('dosya', 'files')}</div>
              </div>
              <button type="button" class="btn-glass-pill violet" data-clean-single="${escHtml(it.item_id)}">${tr('Temizle', 'Clean')}</button>
            </div>`;
        })
        .join('');
    }

    // Single-responsibility link strip to Backup & Undo instead of duplicating the full backup list here
    const undoWrap = $('#cleanupUndoListWrap');
    if (activeUndo.length) {
      undoWrap.innerHTML = `
        <div class="shortcut-strip" style="margin-top:8px;margin-bottom:0;">
          <div class="muted sm">
            ${ci('history')} ${tr(
              `${activeUndo.length} geri yüklenebilir temizlik yedeği hazır (en son: ${activeUndo[0].size_human}).`,
              `${activeUndo.length} restorable cleanup backup(s) ready in vault (latest: ${activeUndo[0].size_human}).`
            )}
          </div>
          <button type="button" class="btn-glass-pill sm-pill" data-jump-view="backups">
            ${ci('history')} ${tr('Yedek & Geri Al\'da Yönet', 'Manage in Backup & Undo')}
          </button>
        </div>`;
    } else {
      undoWrap.innerHTML = '';
    }

    updateCleanupSummary();
    renderDuplicates();
    renderDownloadsLifecycle();
  }

  function syncDownloadsFromScan(items, forceDefaultSelect = false) {
    if (!Array.isArray(items)) return;
    state.downloadsLifecycle = items;
    const validIds = new Set(items.map((x) => x.item_id));
    for (const id of Array.from(state.downloadsSelected)) {
      if (!validIds.has(id)) state.downloadsSelected.delete(id);
    }
    if (!state.downloadsInitialized || forceDefaultSelect) {
      state.downloadsSelected = new Set(
        items.filter((x) => x.default_selected && !x.protected).map((x) => x.item_id)
      );
      state.downloadsInitialized = true;
    }
  }

  async function refreshDownloadsLifecycle(forceSelect = false) {
    try {
      const r = await apiGet('/api/downloads/lifecycle');
      if (Array.isArray(r.items)) {
        syncDownloadsFromScan(r.items, forceSelect);
        renderDownloadsLifecycle();
      }
    } catch (err) {
      toast(err.message, 'warn');
    }
  }

  function renderDownloadsLifecycle() {
    if (!state.downloadsLifecycle.length && state.scan && Array.isArray(state.scan.downloads_lifecycle)) {
      syncDownloadsFromScan(state.scan.downloads_lifecycle, false);
    }
    const items = state.downloadsLifecycle || [];
    const wrap = $('#downloadsLifecycleList');
    const statsEl = $('#dlLifecycleStats');
    if (!wrap) return;

    const recItems = items.filter((x) => x.default_selected && !x.protected);
    const protItems = items.filter((x) => x.protected);
    const recBytes = recItems.reduce((a, b) => a + Number(b.size_bytes || 0), 0);
    if (statsEl) {
      statsEl.innerHTML = `
        <span class="badge-pill warn">${ci('bolt')} ${tr(`${recItems.length} Temizlik Önerisi (${formatBytesJS(recBytes)})`, `${recItems.length} Recommended (${formatBytesJS(recBytes)})`)}</span>
        <span class="badge-pill ok">${ci('shield')} ${tr(`${protItems.length} Yeni / Proje Dosyası Korunuyor`, `${protItems.length} Recent / Project Protected`)}</span>
        <span class="badge-pill cyan">${tr(`Toplam ${items.length} Büyük İndirme`, `Total ${items.length} Large Downloads`)}</span>`;
    }

    if (!items.length) {
      wrap.innerHTML = `<div class="task-row"><div class="task-copy"><div class="task-title">${ci('check')} ${tr('İndirilenler klasöründe 15 MB üzeri kurulum veya arşiv dosyası bulunmadı.', 'No installer or archive files over 15 MB found in Downloads.')}</div></div></div>`;
      updateDownloadsSummary();
      return;
    }

    const badgeForStatus = (key) => {
      if (key === 'installed_old') return 'danger';
      if (key === 'stale_archive' || key === 'installed_recent') return 'warn';
      if (key === 'protected_project') return 'ok';
      return 'cyan';
    };

    wrap.innerHTML = items
      .map((it) => {
        const chk = state.downloadsSelected.has(it.item_id) ? 'checked' : '';
        const rowCls = it.protected ? 'dl-row-protected' : (it.default_selected ? 'dl-row-priority' : '');
        const bCls = badgeForStatus(it.status_key);
        const ageTxt = it.age_days === 0
          ? tr('Bugün', 'Today')
          : tr(`${it.age_days} gün önce`, `${it.age_days}d ago`);
        return `
          <div class="task-row ${rowCls}">
            <input type="checkbox" class="neon-check dl-check" data-dl-id="${escHtml(it.item_id)}" ${chk}>
            <div class="task-copy">
              <div class="task-title">
                <span>${escHtml(it.name)}</span>
                <span class="badge-pill ${bCls}">${escHtml(it.status_label)}</span>
                ${it.protected ? `<span class="badge-pill ok">${ci('shield')} ${tr('Korunur', 'Protected')}</span>` : ''}
              </div>
              <div class="dl-meta-chips">
                <span class="dl-age-chip">${ci('calendar')} ${escHtml(ageTxt)} • ${escHtml(it.modified_at)}</span>
                <span class="dl-age-chip">${escHtml((it.extension || '').toUpperCase())}</span>
                ${it.installed_match ? `<span class="dl-match-chip">${ci('check')} ${tr('Kurulu:', 'Installed:')} ${escHtml(it.installed_match)}</span>` : ''}
              </div>
              <div class="task-meta" style="margin-top:4px;">${escHtml(it.recommendation)}</div>
            </div>
            <div style="text-align:right;margin-right:6px;flex-shrink:0;">
              <strong>${escHtml(it.size_human)}</strong>
              <div class="muted sm">${escHtml(ageTxt)}</div>
            </div>
            <button type="button" class="btn-danger-pill" style="padding:5px 11px;font-size:11px;flex-shrink:0;" data-recycle-dl="${escHtml(it.item_id)}" data-recycle-dl-path="${escHtml(it.path)}">${ci('trash')} ${tr('Geri Dönüşüme Taşı', 'Recycle')}</button>
          </div>`;
      })
      .join('');
    updateDownloadsSummary();
  }

  function updateDownloadsSummary() {
    const items = state.downloadsLifecycle || [];
    const sel = items.filter((x) => state.downloadsSelected.has(x.item_id));
    const bytes = sel.reduce((a, b) => a + Number(b.size_bytes || 0), 0);
    const sumEl = $('#dlSelSummary');
    const btnEl = $('#recycleDownloadsBtn');
    if (sumEl) {
      sumEl.textContent = tr(
        `${sel.length} dosya seçildi • ${formatBytesJS(bytes)} (Geri Dönüşüm Kutusuna taşınır)`,
        `${sel.length} files selected • ${formatBytesJS(bytes)} (moved to Recycle Bin)`
      );
    }
    if (btnEl) btnEl.disabled = sel.length === 0;
  }

  function updateCleanupSummary() {
    const sel = state.cleanupItems.filter((it) => state.cleanupSelected.has(it.item_id));
    const totalB = sel.reduce((a, b) => a + b.total_bytes, 0);
    const totalF = sel.reduce((a, b) => a + b.file_count, 0);
    $('#cleanupSelSummary').textContent = tr(
      `${sel.length} kategori (${totalF.toLocaleString()} dosya) seçildi • ${formatBytesJS(totalB)} temizlenecek`,
      `${sel.length} categories (${totalF.toLocaleString()} files) selected • ${formatBytesJS(totalB)} to clean`
    );
    $('#cleanupRunBtn').disabled = sel.length === 0;
  }

  function renderDuplicates() {
    const groups = state.scan ? state.scan.duplicate_groups : [];
    const wrap = $('#duplicatesList');
    if (!groups.length) {
      wrap.innerHTML = `<div class="task-row"><div class="task-copy"><div class="task-title">${tr('✓ C: diskinde güvenli gereksiz dosya bulunmadı (Belgelerim hariç).', '✓ No safe unnecessary files found on C: (Documents excluded).')}</div></div></div>`;
      $('#dupSelSummary').textContent = tr('0 dosya seçildi', '0 files selected');
      $('#recycleDupsBtn').disabled = true;
      return;
    }

    wrap.innerHTML = groups
      .map((g) => {
        const isCaution = g.advice && g.advice.risk_level === 'caution';
        return `
          <div class="dup-group-card">
            <div class="card-head">
              <strong>[C:] ${escHtml(g.title)}</strong>
              <span class="badge-pill ${isCaution ? 'warn' : 'ok'}">${escHtml(g.advice?.badge_text || '100%')} • ${escHtml(g.total_human)}</span>
            </div>
            <div class="ai-help-box ${isCaution ? 'caution' : ''}">
              <div><strong>${ci('sparkle')} ${tr('AI Güven Kutusu:', 'AI Safety Note:')}</strong> ${escHtml(g.advice?.why_duplicate || '')}</div>
              <div>${escHtml(g.advice?.safe_recommendation || '')}</div>
            </div>
            <div class="task-row" style="border-color:rgba(52,211,153,0.35)">
              <span class="badge-pill ok">${tr('ORİJİNAL', 'ORIGINAL')}</span>
              <div class="task-meta" style="color:#e2e8f0;font-family:Consolas,monospace;">${escHtml(g.original_path)}</div>
            </div>
            ${g.copies.map((c) => {
              const chk = state.dupSelected.has(c.item_id) ? 'checked' : '';
              return `
                <div class="task-row">
                  <input type="checkbox" class="neon-check dup-check" data-dup-id="${escHtml(c.item_id)}" data-dup-path="${escHtml(c.path)}" ${chk}>
                  <div class="task-meta" style="flex:1;color:#f1f5ff;font-family:Consolas,monospace;">${escHtml(c.path)}</div>
                  <span class="muted sm">${escHtml(c.size_human)}</span>
                  <button type="button" class="btn-danger-pill" style="padding:4px 10px;font-size:11px;" data-recycle-one="${escHtml(c.item_id)}" data-recycle-path="${escHtml(c.path)}">${tr('Sil', 'Delete')}</button>
                </div>`;
            }).join('')}
          </div>`;
      })
      .join('');
    updateDupSummary();
  }

  function updateDupSummary() {
    const groups = state.scan ? state.scan.duplicate_groups : [];
    let cnt = 0, bytes = 0;
    for (const g of groups) {
      for (const c of g.copies) {
        if (state.dupSelected.has(c.item_id)) { cnt++; bytes += c.size_bytes; }
      }
    }
    $('#dupSelSummary').textContent = tr(
      `${cnt} kopya seçildi • ${formatBytesJS(bytes)} (Geri Dönüşüm Kutusuna taşınır)`,
      `${cnt} copies selected • ${formatBytesJS(bytes)} (moved to Recycle Bin)`
    );
    $('#recycleDupsBtn').disabled = cnt === 0;
  }

  // ==================== BACKUPS & REVERT VIEW ====================
  function renderBackups() {
    const snaps = state.backups.snapshots || [];
    const sWrap = $('#snapshotsList');
    const snapBadge = $('#snapCountBadge');
    const vaultBadge = $('#vaultCountBadge');

    const vs = state.backups.value_summary;
    const ledgerGrid = $('#valueLedgerGrid');
    const ledgerTitle = $('#valueLedgerTitle');
    const ledgerTag = $('#valueLedgerTag');
    if (ledgerTitle) ledgerTitle.textContent = tr('Kazanım Geçmişi (Ölçülebilir Değer Özeti)', 'Value Ledger (Measurable Gains)');
    if (ledgerTag) ledgerTag.textContent = tr('Gerçek Kayıtlar', 'Verified History');
    if (ledgerGrid) {
      const freedTxt = vs?.total_freed_human || '0 B';
      const capCnt = Number(vs?.capsules_run_count || 0);
      const optCnt = Number(vs?.startup_optimized_count || 0) + Number(vs?.network_tweaks_count || 0);
      const snapCnt = Number(vs?.total_snapshots_count ?? snaps.length);
      const revCnt = Number(vs?.reverted_count || 0);
      ledgerGrid.innerHTML = `
        <div class="spec-tile">
          <div class="spec-k">${tr('Kazanılan Disk Alanı', 'Disk Space Reclaimed')}</div>
          <div class="spec-v" style="color:#34d399">${escHtml(freedTxt)}</div>
        </div>
        <div class="spec-tile">
          <div class="spec-k">${tr('Çalıştırılan Kapsüller', 'Capsules Applied')}</div>
          <div class="spec-v">${capCnt}</div>
        </div>
        <div class="spec-tile">
          <div class="spec-k">${tr('Başlangıç & Ağ Optimizasyonu', 'Startup & Network Tweaks')}</div>
          <div class="spec-v">${optCnt}</div>
        </div>
        <div class="spec-tile">
          <div class="spec-k">${tr('Korunan Yedek / Geri Alınan', 'Snapshots / Reverted')}</div>
          <div class="spec-v">${snapCnt} / ${revCnt}</div>
        </div>`;
    }

    if (snapBadge) snapBadge.textContent = String(snaps.length);

    const catTagForSnap = (cid) => {
      const k = String(cid || '').toLowerCase();
      if (k === 'smart_dns') return tr('Akıllı DNS', 'Smart DNS');
      if (k === 'network_latency') return tr('TCP/IP Ağ', 'TCP/IP Network');
      if (k === 'storage_hibernate') return tr('SSD / Hazırda Beklet', 'SSD / Hibernate');
      if (k === 'startup_manager') return tr('Başlangıç & Görev', 'Startup & Task');
      if (k === 'manual') return tr('Manuel Yedek', 'Manual');
      if (k.startsWith('ai_') || k === 'optimizer') return tr('İnce Ayar', 'Single Tweak');
      if (k === 'quick_health') return tr('Kısa Sağlık', 'Quick Health');
      return tr('Kapsül', 'Capsule');
    };

    if (!snaps.length) {
      sWrap.innerHTML = `
        <div class="backup-empty-card">
          <div class="title-with-ico">${ci('shield-check')} <strong>${tr('Henüz sistem ayar yedeği oluşmadı', 'No system settings backups yet')}</strong></div>
          <p>${tr(
            'Bir Kapsül başlattığınızda, Akıllı DNS / TCP-IP Düşük Gecikme Modu uyguladığınızda veya tekil ince ayar değiştirdiğinizde önceki Windows ayarlarınız otomatik olarak burada yedeklenir.',
            'Whenever you launch a Capsule, apply Smart DNS or TCP/IP Low-Latency Mode, or change an individual tweak, your previous Windows settings will automatically appear here.'
          )}</p>
          <button type="button" class="btn-glass-pill violet" data-trigger-manual-snap="1">${ci('plus')} ${tr('Şimdi Manuel Yedek Al', 'Create Manual Snapshot Now')}</button>
        </div>`;
    } else {
      sWrap.innerHTML = snaps
        .map((s) => {
          const whatLines = Array.isArray(s.changes_summary) && s.changes_summary.length
            ? s.changes_summary.slice(0, 3)
            : [tr('Güç planı, Oyun Modu, Game DVR ve görsel efektlerin anlık yedeği kaydedildi.', 'Snapshot of power plan, Game Mode, Game DVR, and visual settings saved.')];
          return `
            <article class="backup-entry-card ${s.reverted ? 'reverted' : ''}">
              <div class="backup-entry-top">
                <div class="task-title">
                  ${ci('history')}
                  <span>${escHtml(stripLeadingIcon(s.label))}</span>
                  <span class="badge-pill cyan">${escHtml(catTagForSnap(s.capsule_id))}</span>
                </div>
                <span class="badge-pill ${s.reverted ? 'ok' : 'warn'}">${s.reverted ? `${ci('check')} ${tr('Geri Alındı', 'Reverted')}` : tr('Geri Alınabilir', 'Ready to Revert')}</span>
              </div>
              <div class="backup-entry-meta">
                <span>${ci('calendar')} <strong>${tr('Tarih:', 'Date:')}</strong> ${escHtml(s.created_at)}</span>
                <span>ID: ${escHtml(s.snapshot_id)}</span>
              </div>
              <div class="backup-what-box">
                <div class="backup-what-label">${tr('Ne değişti?', 'What changed?')}</div>
                <div>${whatLines.map((ln) => escHtml(ln)).join('<br>')}</div>
              </div>
              <div class="backup-entry-actions">
                <button type="button" class="${s.reverted ? 'btn-glass-pill' : 'btn-neon-primary'}" data-restore-snap="${escHtml(s.snapshot_id)}">${ci('history')} ${tr('Tek Tıkla Geri Al', '1-Click Revert')}</button>
                <button type="button" class="btn-glass-pill" data-delete-snap="${escHtml(s.snapshot_id)}">${ci('trash')} ${tr('Kaydı Sil', 'Delete')}</button>
              </div>
            </article>`;
        })
        .join('');
    }

    const cbWrap = $('#cleanupBackupsList');
    const cBks = state.backups.cleanup_backups || [];
    const rLogs = state.backups.recycle_logs || [];
    if (vaultBadge) vaultBadge.textContent = String(cBks.length + rLogs.length);

    const htmlParts = [];
    if (cBks.length) {
      htmlParts.push(`<div class="backup-subgrp-label">${tr('Geri Yüklenebilir Kasa Dosyaları', 'Restorable Cache Vault')}</div>`);
      for (const b of cBks) {
        const badge = b.reverted
          ? `<span class="badge-pill ok">${ci('check')} ${tr('Geri Yüklendi', 'Restored')}</span>`
          : (b.purged
              ? `<span class="badge-pill">${tr('Kalıcı Boşaltıldı', 'Purged')}</span>`
              : `<span class="badge-pill cyan">${tr('Kasada Saklanıyor', 'Stored in Vault')}</span>`);
        const catsTxt = (b.categories || []).slice(0, 4).join(', ') || tr('C: Önbellek / Geçici Dosyalar', 'C: Caches / Temporary Files');
        htmlParts.push(`
          <article class="backup-entry-card ${b.reverted || b.purged ? 'reverted' : ''}">
            <div class="backup-entry-top">
              <div class="task-title">${ci('disk')} <span>${escHtml(b.label)}</span></div>
              ${badge}
            </div>
            <div class="backup-entry-meta">
              <span>${ci('calendar')} <strong>${tr('Tarih:', 'Date:')}</strong> ${escHtml(b.created_at)}</span>
              <span><strong>${b.file_count.toLocaleString()}</strong> ${tr('dosya', 'files')} • <strong>${escHtml(b.size_human)}</strong></span>
            </div>
            <div class="backup-what-box">
              <div class="backup-what-label">${tr('Ne temizlendi?', 'What was cleaned?')}</div>
              <div>${escHtml(catsTxt)}</div>
            </div>
            ${!b.reverted && !b.purged ? `
              <div class="backup-entry-actions">
                <button type="button" class="btn-neon-primary" data-undo-clean="${escHtml(b.batch_id)}">${ci('history')} ${tr('Tek Tıkla Geri Yükle', '1-Click Restore')}</button>
                <button type="button" class="btn-glass-pill" data-purge-clean="${escHtml(b.batch_id)}">${ci('trash')} ${tr('Kalıcı Boşalt', 'Purge Permanently')}</button>
              </div>` : ''}
          </article>`);
      }
    }

    if (rLogs.length) {
      htmlParts.push(`<div class="backup-subgrp-label">${tr('Geri Dönüşüm Kutusu Geçmişi', 'Recycle Bin History')}</div>`);
      for (const r of rLogs) {
        htmlParts.push(`
          <article class="backup-entry-card">
            <div class="backup-entry-top">
              <div class="task-title">${ci('trash')} <span>${r.file_count} ${tr('dosya Geri Dönüşüme taşındı', 'file(s) moved to Recycle Bin')} (${escHtml(r.size_human)})</span></div>
              <span class="badge-pill ok">${tr('Güvenli Silme', 'Safe Recycle')}</span>
            </div>
            <div class="backup-entry-meta">
              <span>${ci('calendar')} <strong>${tr('Tarih:', 'Date:')}</strong> ${escHtml(r.created_at)}</span>
            </div>
            <div class="backup-what-box">
              <div class="backup-what-label">${tr('Taşınan dosyalar', 'Moved files')}</div>
              <div>${escHtml((r.sample_files || []).join(', ') || '—')}</div>
            </div>
            <div class="backup-entry-actions">
              <button type="button" class="btn-glass-pill" data-open-recycle="1">${ci('external')} ${tr('Geri Dönüşüm Kutusunu Aç', 'Open Recycle Bin')}</button>
            </div>
          </article>`);
      }
    }

    if (!htmlParts.length) {
      cbWrap.innerHTML = `
        <div class="backup-empty-card">
          <div class="title-with-ico">${ci('disk')} <strong>${tr('Temizlenen dosya kasası şu an boş', 'Cleaned file vault is currently empty')}</strong></div>
          <p>${tr(
            'Disk Temizleme sekmesinden çerez veya önbellek temizlediğinizde dosyalar kasa yedeğine alınır; sildiğiniz gereksiz kopya ve büyük indirme dosyaları ise Windows Geri Dönüşüm Kutusu geçmişinde listelenir.',
            'When you clean cookies or caches from Disk Cleanup, backups are saved to this vault; recycled duplicate files and large downloads appear in Recycle Bin history.'
          )}</p>
          <button type="button" class="btn-glass-pill" data-jump-view="cleanup">${ci('disk')} ${tr('Disk Temizlemeye Git', 'Open Disk Cleanup')}</button>
        </div>`;
    } else {
      cbWrap.innerHTML = htmlParts.join('');
    }
  }

  // ==================== AI ASSISTANT PAGE ====================
  function renderAiCommands() {
    const cmds = [
      [tr('Oyunlarda FPS drop neden olur, nasıl çözülür?', 'Why do FPS drops happen and how do I fix them?'), tr('FPS Drop & Stutter Rehberi', 'FPS Drop & Stutter Guide'), tr('Termal, RAM, EcoQoS, shader & sürücü kontrolü', 'Thermals, RAM, EcoQoS, shader & driver checklist')],
      [tr('EcoQoS işlemci ömrünü kısaltır mı?', 'Does EcoQoS reduce CPU lifespan?'), tr('EcoQoS & İşlemci Güvenliği', 'EcoQoS & CPU Lifespan'), tr('Arka plan freni nasıl çalışır, zarar verir mi?', 'How background throttling works & hardware safety')],
      [tr('CPU ve GPU sıcaklığı kaç derece olmalı?', 'What are safe CPU and GPU temperatures?'), tr('İdeal CPU / GPU Sıcaklıkları', 'Safe CPU & GPU Temps'), tr('Boşta, oyun, yük & hotspot sınır değerleri', 'Idle, gaming, load & hotspot thresholds')],
      [tr('RAM neden boşta %50 dolu görünüyor?', 'Why is RAM 50% used at idle?'), tr('RAM Önbellek & XMP Rehberi', 'RAM Cache & XMP Guide'), tr('SysMain, Standby List, Dual-Channel & pagefile', 'SysMain, Standby List, Dual-Channel & pagefile')],
      [tr("SSD'ye defrag yapılır mı? TRIM nedir?", 'Should you defrag an SSD? What is TRIM?'), tr('SSD Sağlığı, TRIM & Boş Alan', 'SSD Health, TRIM & Free Space'), tr('TBW ömrü, %15 boş alan & hiberfil.sys', 'TBW endurance, 15% free space & hiberfil.sys')],
      [tr('AcPowerNotification kapatırsam ne olur?', 'Is it safe to disable AcPowerNotification?'), tr('Başlangıç & OEM Uygulama Sorgusu', 'Live Startup & OEM Lookup'), tr('Listendeki herhangi bir uygulamanın adını sor', 'Ask about any app in your Startup Manager')],
      [tr('Mavi ekran MEMORY_MANAGEMENT nedir?', 'What does BSOD MEMORY_MANAGEMENT mean?'), tr('Mavi Ekran & Windows Hata Kodları', 'BSOD & Windows Error Codes'), tr('4101 TDR, 41 Kernel-Power, DDU & SFC/DISM', '4101 TDR, 41 Kernel-Power, DDU & SFC/DISM')],
      [tr('Ping, Jitter ve Bufferbloat nasıl düşer?', 'How do I reduce Ping, Jitter and Bufferbloat?'), tr('Ağ Gecikmesi, DNS & TCP/IP', 'Network Latency, DNS & TCP/IP'), tr('Wi-Fi vs Ethernet, QoS/SQM & canlı DNS testi', 'Wi-Fi vs Ethernet, QoS/SQM & live DNS test')],
      [tr('Windows hata günlüğünü analiz et', 'Analyze Windows error log'), tr('Canlı Windows Hata Merkezi', 'Live Windows Event Center'), tr('Son 72 saatlik gerçek GPU, SSD & çökme taraması', 'Live 72h GPU, SSD & crash log scan')],
      [tr('Bana özel AI öneri raporu çıkar', 'Give me a personalized AI report'), tr('Kişisel Canlı Sistem Teşhisi', 'Personalized Live Diagnostics'), tr('Anlık CPU/GPU/RAM/Disk verinle özel aksiyon planı', 'Actionable plan built from your live telemetry')],
      [tr('RAM kullanımını ne tüketiyor?', 'What is using my RAM?'), tr('Canlı RAM Dedektifi', 'Live RAM Detective'), tr('En çok bellek yiyen ilk 5 süreç & çözüm', 'Top 5 RAM hogs & safe trimming')],
      [tr('Yedek ve Geri Al nasıl çalışır?', 'How do Backups & Undo work?'), tr('Yedek & Dry-Run Önizleme', 'Backups & Dry-Run Preview'), tr('Her değişikliğin tek tıkla nasıl geri alındığı', 'How every change is safely snapshotted & reverted')],
    ];
    $('#aiCommandList').innerHTML = cmds
      .map(([c, t, d]) => `<button type="button" class="cmd-card" data-send-cmd="${escHtml(c)}"><div class="cmd-code">${escHtml(c)}</div><div class="task-title">${escHtml(t)}</div><div class="task-meta">${escHtml(d)}</div></button>`)
      .join('');

    const chips = [
      tr('Oyunlarda FPS drop neden olur?', 'Why do FPS drops happen?'),
      tr('EcoQoS işlemci ömrünü kısaltır mı?', 'Does EcoQoS hurt CPU lifespan?'),
      tr('RAM neden boşta %50 dolu görünüyor?', 'Why is RAM 50% used at idle?'),
      tr("SSD'ye defrag yapılır mı?", 'Should I defrag an SSD?'),
      tr('CPU kaç derece olmalı?', 'What are safe CPU temps?'),
      tr('XMP profili nedir?', 'What is XMP?'),
      tr('Mavi ekran kodları ne anlama gelir?', 'What do BSOD codes mean?'),
      tr('Bana özel AI öneri raporu çıkar', 'Give me a personalized AI report'),
    ];
    const chipWrap = $('#aiQuickChips');
    if (chipWrap) {
      chipWrap.innerHTML = chips
        .map((q) => `<button type="button" class="ai-chip" data-send-cmd="${escHtml(q)}">${ci('sparkle')} ${escHtml(q)}</button>`)
        .join('');
    }

    if (!state.chatSeeded) {
      state.chatSeeded = true;
      appendChatBubble(
        'Core Optimizer AI',
        tr(
          'Merhaba! Ben Core Optimizer AI — 80+ konuluk genişletilmiş çevrimdışı sistem soru-cevap kütüphanesi + canlı PC teşhis motoru ile çalışırım (internet gerektirmez).\n\n• Donanım & FPS sor: "FPS drop neden olur?", "CPU/GPU kaç derece olmalı?", "XMP nedir?", "SSD\'ye defrag yapılır mı?", "HAGS açılmalı mı?"\n• Uygulama & Özellik sor: "EcoQoS işlemci ömrünü kısaltır mı?", "AcPowerNotification kapatırsam ne olur?", "hiberfil.sys nedir?"\n• Canlı teşhis iste: "Bana özel rapor çıkar", "RAM\'i ne tüketiyor?", "Windows hata günlüğünü analiz et" veya /gaming, /gerial yaz!\n\nNot: Yalnızca bilgisayar, donanım, Windows, ağ ve sistem optimizasyonu konularına yanıt veririm.',
          "Hello! I'm Core Optimizer AI — powered by an 80+ topic offline PC/Windows Q&A library plus live hardware diagnostics (100% local, no internet required).\n\n• Hardware & FPS Q&A: 'Why do FPS drops happen?', 'Safe CPU/GPU temps?', 'What is XMP?', 'Should I defrag an SSD?', 'What is HAGS?'\n• Features & Live Apps: 'Does EcoQoS hurt CPU lifespan?', 'Is it safe to disable AcPowerNotification?', 'What is hiberfil.sys?'\n• Live Diagnostics: 'Give me a personalized report', 'What is using my RAM?', or commands like /gaming, /revert!\n\nNote: I strictly focus on PC, Windows, hardware, networking, and system optimization."
        ),
        false,
        [
          { label: tr('FPS Drop Neden Olur?', 'Why Do FPS Drops Happen?'), icon: 'bolt', action: 'send_prompt', payload: tr('Oyunlarda FPS drop neden olur, nasıl çözülür?', 'Why do FPS drops happen and how do I fix them?') },
          { label: tr('Kişisel AI Öneri Raporu', 'Personalized AI Report'), icon: 'sparkle', action: 'send_prompt', payload: tr('Bana özel AI öneri raporu çıkar', 'Give me a personalized AI report') },
          { label: tr('Windows Hata Analizi', 'Windows Error Check'), icon: 'radar', action: 'send_prompt', payload: tr('Windows hata günlüğünü analiz et', 'Analyze Windows error log') },
        ],
        true
      );
    }
  }

  async function openExplainModal(payload) {
    const dlg = $('#explainModal');
    if (!dlg) return;
    const titleEl = $('#explainModalTitle');
    const catEl = $('#explainModalCategory');
    const badgeEl = $('#explainSafetyBadge');
    const whatLbl = $('#explainWhatLbl');
    const impactLbl = $('#explainImpactLbl');
    const undoLbl = $('#explainUndoLbl');
    const whatEl = $('#explainWhatTxt');
    const impactEl = $('#explainImpactTxt');
    const undoEl = $('#explainUndoTxt');
    const askBtn = $('#explainAskAiBtn');
    const askTxt = $('#explainAskAiTxt');
    const actBtn = $('#explainActionBtn');

    if (whatLbl) whatLbl.textContent = tr('Ne İşe Yarar?', 'What Is It?');
    if (impactLbl) impactLbl.textContent = tr('Değiştirirsem / Kapatırsam Ne Olur?', 'What Happens If Changed / Disabled?');
    if (undoLbl) undoLbl.textContent = tr('Geri Alma & Güvenlik Garantisi', 'Undo & Safety Guarantee');
    if (askTxt) askTxt.textContent = tr("AI Asistan'a Sor", 'Ask AI Assistant');
    if (titleEl) titleEl.textContent = payload?.name || tr('Açıklama Yükleniyor...', 'Loading Explanation...');
    if (catEl) catEl.textContent = tr('Core Optimizer Bilgi Motoru', 'Core Optimizer Knowledge Engine');
    if (badgeEl) {
      badgeEl.className = 'badge-pill cyan';
      badgeEl.textContent = '...';
    }
    if (whatEl) whatEl.textContent = tr('Açıklama hazırlanıyor...', 'Preparing explanation...');
    if (impactEl) impactEl.textContent = '—';
    if (undoEl) undoEl.textContent = '—';
    if (actBtn) actBtn.classList.add('hidden');

    if (!dlg.open) dlg.showModal();

    try {
      const card = await apiPost('/api/ai/explain', payload || {});
      if (titleEl) titleEl.textContent = card.title || payload?.name || tr('Özellik Açıklaması', 'Feature Explanation');
      if (catEl) catEl.textContent = card.category || tr('Core Optimizer Bilgi Motoru', 'Core Optimizer Knowledge Engine');
      if (badgeEl) {
        const cls = card.safety_level === 'safe' ? 'ok'
          : card.safety_level === 'protected' ? 'ok'
          : card.safety_level === 'caution' ? 'warn'
          : 'cyan';
        badgeEl.className = `badge-pill ${cls}`;
        badgeEl.textContent = card.safety_badge || '—';
      }
      if (whatEl) whatEl.textContent = card.what_is_it || '—';
      if (impactEl) impactEl.textContent = card.impact_if_changed || '—';
      if (undoEl) undoEl.textContent = card.undo_info || '—';

      if (askBtn) {
        askBtn.onclick = () => {
          dlg.close();
          switchView('ai');
          const askQ = tr(
            `${card.title || payload?.name || 'Bu özellik'} nedir, kapatırsam veya değiştirirsem ne olur?`,
            `What is ${card.title || payload?.name || 'this feature'} and what happens if I change or disable it?`
          );
          sendAiMessage(askQ);
        };
      }

      if (actBtn) {
        if (card.action_label && card.action_type) {
          actBtn.classList.remove('hidden');
          actBtn.innerHTML = `${ci('bolt')} ${escHtml(card.action_label)}`;
          actBtn.onclick = () => {
            dlg.close();
            if (card.action_type === 'nav' && card.action_payload) {
              switchView(card.action_payload);
            } else if (card.action_type === 'send_prompt' && card.action_payload) {
              switchView('ai');
              sendAiMessage(card.action_payload);
            }
          };
        } else {
          actBtn.classList.add('hidden');
          actBtn.onclick = null;
        }
      }
    } catch (err) {
      if (whatEl) whatEl.textContent = tr(`Açıklama alınamadı: ${err.message}`, `Could not load explanation: ${err.message}`);
    }
  }

  function formatChatTextSafe(raw) {
    return escHtml(raw || '')
      .replace(/`([^`\n]+)`/g, '<code class="chat-code">$1</code>')
      .replace(/\*\*([^*\n]+)\*\*/g, '<strong>$1</strong>');
  }

  function appendChatBubble(sender, text, isUser = false, actions = [], typewriter = false) {
    const feed = $('#aiChatFeed');
    const div = document.createElement('div');
    div.className = `chat-bubble ${isUser ? 'user' : ''}`;
    div.innerHTML = `<div class="chat-sender">${isUser ? '' : `${ci('sparkle')} `}${escHtml(stripLeadingIcon(sender))}</div><div class="chat-text"></div>`;
    feed.appendChild(div);
    const txtEl = div.querySelector('.chat-text');

    const addActions = () => {
      if (actions && actions.length) {
        const bar = document.createElement('div');
        bar.className = 'chat-actions';
        bar.innerHTML = actions
          .map((a) => `<button type="button" class="btn-glass-pill violet" data-ai-act="${escHtml(a.action)}" data-ai-payload="${escHtml(a.payload || '')}">${a.icon ? `${ci(a.icon)} ` : ''}${escHtml(stripLeadingIcon(a.label))}</button>`)
          .join('');
        div.appendChild(bar);
      }
      feed.scrollTop = feed.scrollHeight;
    };

    if (isUser || !typewriter || state.motionPaused) {
      if (isUser) txtEl.textContent = text;
      else txtEl.innerHTML = formatChatTextSafe(text);
      addActions();
    } else {
      let i = 0;
      const tick = () => {
        i = Math.min(text.length, i + 16);
        if (i < text.length) {
          txtEl.textContent = text.slice(0, i);
          feed.scrollTop = feed.scrollHeight;
          setTimeout(tick, 12);
        } else {
          txtEl.innerHTML = formatChatTextSafe(text);
          addActions();
        }
      };
      tick();
    }
  }

  function renderToolScanningState(stage, toolKey, minDurationMs = 5000) {
    if (!stage) return null;
    const metaMap = {
      stutter: {
        ico: 'radar',
        title: tr('Windows Hata & Olay Günlüğü Taranıyor...', 'Scanning Windows Error & Event Logs...'),
        tag: 'EVENT LOG • WIN32',
        phases: [
          tr('1/4 • Windows System olay günlüğü okunuyor...', '1/4 • Reading Windows System event logs...'),
          tr('2/4 • Application çökme, donma ve .NET kayıtları taranıyor...', '2/4 • Scanning Application crashes, hangs & .NET errors...'),
          tr('3/4 • GPU sürücü (TDR), SSD I/O ve arka plan servisleri sınıflandırılıyor...', '3/4 • Classifying GPU TDR, SSD I/O & background services...'),
          tr('4/4 • Zararsız Windows gürültüsü ayıklanıyor ve çözüm planı hazırlanıyor...', '4/4 • Filtering benign Windows noise & preparing fixes...'),
        ],
      },
      drivers: {
        ico: 'driver',
        title: tr('Donanım Sürücüleri Taranıyor...', 'Scanning Hardware Drivers...'),
        tag: 'DRIVER AUDIT',
        phases: [
          tr('1/4 • Yüklü Windows donanım sürücüleri listeleniyor...', '1/4 • Listing installed Windows hardware drivers...'),
          tr('2/4 • GPU, ses, yonga seti ve ağ sürücü tarihleri inceleniyor...', '2/4 • Checking GPU, audio, chipset & network driver dates...'),
          tr('3/4 • Resmi üretici sürümleri doğrulanıyor...', '3/4 • Verifying official vendor driver versions...'),
          tr('4/4 • Güncellik raporu hazırlanıyor...', '4/4 • Building driver freshness report...'),
        ],
      },
      integrity: {
        ico: 'shield-check',
        title: tr('Windows Sistem Bütünlüğü Doğrulanıyor...', 'Verifying Windows System Integrity...'),
        tag: 'CORE INTEGRITY',
        phases: [
          tr('1/4 • Çekirdek Windows sistem dosyaları kontrol ediliyor...', '1/4 • Checking core Windows system files...'),
          tr('2/4 • Kritik Windows servis durumları doğrulanıyor...', '2/4 • Verifying critical Windows services...'),
          tr('3/4 • CBS.log bileşen kayıtları taranıyor...', '3/4 • Scanning CBS.log component records...'),
          tr('4/4 • Bütünlük skoru hesaplanıyor...', '4/4 • Calculating integrity score...'),
        ],
      },
      thermal: {
        ico: 'thermometer',
        title: tr('Canlı Termal Sensörler Okunuyor...', 'Reading Live Thermal Sensors...'),
        tag: 'THERMAL TELEMETRY',
        phases: [
          tr('1/4 • GPU canlı sıcaklık, güç ve fan devri okunuyor...', '1/4 • Reading live GPU temp, power & fan speed...'),
          tr('2/4 • İşlemci ve anakart sensörleri örnekleniyor...', '2/4 • Sampling processor and motherboard sensors...'),
          tr('3/4 • Windows soğutma ilkesi kontrol ediliyor...', '3/4 • Checking Windows cooling policy...'),
          tr('4/4 • Termal sensör özeti hazırlanıyor...', '4/4 • Preparing thermal sensor summary...'),
        ],
      },
      bloat: {
        ico: 'bolt',
        title: tr('Arka Plan Yükleri & Disk Envanteri Taranıyor...', 'Scanning Background Loads & Disk Inventory...'),
        tag: 'PROCESS RADAR',
        phases: [
          tr('1/4 • Çalışan arka plan süreçleri gruplanıyor...', '1/4 • Grouping running background processes...'),
          tr('2/4 • OEM, WebView2 ve indeksleyici kümeleri ölçülüyor...', '2/4 • Measuring OEM, WebView2 & indexing clusters...'),
          tr('3/4 • Geliştirici ve AI önbellek klasörleri taranıyor...', '3/4 • Scanning developer and local AI cache folders...'),
          tr('4/4 • Suçlu radarı raporu derleniyor...', '4/4 • Compiling villain radar report...'),
        ],
      },
      optimizer: {
        ico: 'sliders',
        title: tr('Windows İnce Ayarları Okunuyor...', 'Reading Windows Fine-Tuning State...'),
        tag: 'FINE TUNING',
        phases: [
          tr('1/4 • Windows kayıt defteri performans anahtarları okunuyor...', '1/4 • Reading Windows registry performance keys...'),
          tr('2/4 • Güç, oyun ve bellek ayarları karşılaştırılıyor...', '2/4 • Comparing power, gaming & memory settings...'),
          tr('3/4 • Donanıma özel optimizasyon puanı hesaplanıyor...', '3/4 • Calculating hardware-specific score...'),
          tr('4/4 • Tekil ince ayar listesi hazırlanıyor...', '4/4 • Preparing single-tweak checklist...'),
        ],
      },
      specs: {
        ico: 'cpu',
        title: tr('Donanım Profili Okunuyor...', 'Reading Hardware Profile...'),
        tag: 'HARDWARE SPECS',
        phases: [
          tr('1/4 • İşlemci ve bellek bilgileri okunuyor...', '1/4 • Reading CPU and memory specs...'),
          tr('2/4 • GPU ve DirectX profilleri sorgulanıyor...', '2/4 • Querying GPU and DirectX profiles...'),
          tr('3/4 • Anakart ve BIOS sürümü okunuyor...', '3/4 • Reading motherboard and BIOS version...'),
          tr('4/4 • Donanım kartları hazırlanıyor...', '4/4 • Preparing hardware profile...'),
        ],
      },
      startup: {
        ico: 'play',
        title: tr('Başlangıç Uygulamaları & Zamanlanmış Görevler Taranıyor...', 'Scanning Startup Apps & Scheduled Tasks...'),
        tag: 'STARTUP • TASKS',
        phases: [
          tr('1/4 • HKCU / HKLM Run başlangıç kayıtları okunuyor...', '1/4 • Reading HKCU / HKLM Run registry entries...'),
          tr('2/4 • Windows StartupApproved etkin/pasif durumları eşleştiriliyor...', '2/4 • Matching Windows StartupApproved enabled/disabled states...'),
          tr('3/4 • Üçüncü parti arka plan zamanlanmış görevleri taranıyor...', '3/4 • Scanning third-party background scheduled tasks...'),
          tr('4/4 • Açılış etkisi ve güvenlik korumaları sınıflandırılıyor...', '4/4 • Classifying boot impact & safety protections...'),
        ],
      },
      storage: {
        ico: 'disk',
        title: tr('SSD Sağlığı & Disk Haritası Taranıyor...', 'Scanning SSD Health & Disk Treemap...'),
        tag: 'NVME SMART • TREEMAP',
        phases: [
          tr('1/4 • Fiziksel SSD/NVMe sağlık ve S.M.A.R.T. verileri okunuyor...', '1/4 • Reading physical SSD/NVMe health & S.M.A.R.T. data...'),
          tr('2/4 • DriverStore GPU kalıntıları, hiberfil ve önbellekler ölçülüyor...', '2/4 • Measuring DriverStore GPU leftovers, hiberfil & caches...'),
          tr('3/4 • En çok SSD yazma yapan arka plan süreçleri sıralanıyor...', '3/4 • Ranking top SSD-writing background processes...'),
          tr('4/4 • Paralel görsel disk haritası (Treemap) oluşturuluyor...', '4/4 • Building parallel visual disk treemap...'),
        ],
      },
    };
    const m = metaMap[toolKey] || {
      ico: 'sparkle',
      title: tr('Canlı Veriler Taranıyor...', 'Scanning Live Telemetry...'),
      tag: 'LIVE SCAN',
      phases: [
        tr('1/4 • Sistem telemetrisi toplanıyor...', '1/4 • Collecting system telemetry...'),
        tr('2/4 • Kayıtlar analiz ediliyor...', '2/4 • Analyzing records...'),
        tr('3/4 • Bulgular sınıflandırılıyor...', '3/4 • Classifying findings...'),
        tr('4/4 • Sonuçlar hazırlanıyor...', '4/4 • Preparing results...'),
      ],
    };

    const tipPool = [
      {
        ico: 'disk',
        tag: tr('SSD Performansı', 'SSD Performance'),
        text: tr(
          'C: SSD diskinde en az %15–20 boş alan bırakmak SLC önbelleğini korur ve yazma takılmalarını önler.',
          'Keeping at least 15–20% free space on your C: SSD preserves SLC cache and prevents write stutters.'
        ),
      },
      {
        ico: 'cpu',
        tag: tr('EcoQoS Freni', 'EcoQoS Throttling'),
        text: tr(
          'Oyun ve Kurgu kapsülleri arka plan yardımcılarını Verimlilik Moduna alarak %1 Low FPS akıcılığını artırır.',
          'Gaming & Editing capsules put background helpers into Efficiency Mode to boost 1% low FPS smoothness.'
        ),
      },
      {
        ico: 'globe',
        tag: tr('Düşük Ping & Jitter', 'Low Ping & Jitter'),
        text: tr(
          'Akıllı DNS ve TCP/IP Düşük Gecikme Modu (Nagle/ACK) rekabetçi oyunlarda paket gecikmesi dalgalanmasını düşürür.',
          'Smart DNS and TCP/IP Low-Latency Mode (Nagle/ACK) reduce packet jitter spikes in online games.'
        ),
      },
      {
        ico: 'radar',
        tag: tr('Olay Günlüğü', 'Event Log Insight'),
        text: tr(
          'DistributedCOM 10016 gibi kayıtlar zararsız Windows gürültüsüdür; Core Optimizer bunları otomatik ayıklar.',
          'Entries like DistributedCOM 10016 are benign Windows noise; Core Optimizer filters them automatically.'
        ),
      },
      {
        ico: 'gamepad',
        tag: tr('Xbox Game DVR', 'Xbox Game DVR'),
        text: tr(
          'Arka plan ekran kaydını (Game DVR) kapatmak hem GPU kodlayıcı yükünü hem de mikro takılmaları azaltır.',
          'Disabling background Game DVR capture cuts GPU encoder overhead and reduces micro-stuttering.'
        ),
      },
      {
        ico: 'thermometer',
        tag: tr('Termal Darboğaz', 'Thermal Throttling'),
        text: tr(
          'GPU veya CPU 80 °C üzerine çıktığında saat hızı düşer; ağır yük öncesi Performans soğutma profiline geçin.',
          'Clocks throttle once GPU or CPU passes 80 °C; switch to Performance cooling before heavy sessions.'
        ),
      },
      {
        ico: 'history',
        tag: tr('%100 Geri Alınabilir', '100% Reversible'),
        text: tr(
          'Her kapsül, DNS ve ince ayar öncesi otomatik BackupSnapshot alınır; tek tıkla eski Windows ayarlarına dönersiniz.',
          'Every capsule, DNS change, and tweak saves a BackupSnapshot first so you can revert in 1 click.'
        ),
      },
      {
        ico: 'bolt',
        tag: tr('Başlangıç Hızı', 'Faster Boot'),
        text: tr(
          'Windows açılışındaki gereksiz uygulamaları 6 ve altında tutmak hem açılışı hızlandırır hem boşta RAM kazandırır.',
          'Keeping startup apps at 6 or fewer speeds up Windows boot and frees idle background RAM.'
        ),
      },
      {
        ico: 'driver',
        tag: tr('GPU Sürücüsü (TDR)', 'GPU Drivers (TDR)'),
        text: tr(
          'Ekran kartı sürücü sıfırlamaları (Event 4101) çoğu zaman eski sürücü veya yüksek sıcaklıktan kaynaklanır.',
          'GPU driver resets (Event 4101) are most often caused by outdated drivers or excessive heat.'
        ),
      },
      {
        ico: 'shield-check',
        tag: tr('Belgelerim Koruması', 'Documents Safety'),
        text: tr(
          'Disk Temizleme yalnızca geçici önbellekleri hedef alır; Belgelerim ve proje klasörlerinize asla dokunulmaz.',
          'Disk Cleanup only targets temporary caches; your Documents and project folders are strictly protected.'
        ),
      },
      {
        ico: 'sliders',
        tag: tr('RAM & XMP / D.O.C.P', 'RAM XMP / D.O.C.P'),
        text: tr(
          'BIOS üzerinden XMP / D.O.C.P profilini açmak bellek bant genişliğini artırarak CPU darboğazlı oyunlarda +%8–15 FPS sağlar.',
          'Enabling XMP / D.O.C.P in BIOS boosts memory bandwidth and can add 8–15% FPS in CPU-bound games.'
        ),
      },
      {
        ico: 'sparkle',
        tag: tr('Bufferbloat Notu', 'Bufferbloat Grade'),
        text: tr(
          'Oyun sırasında arka plan indirmelerini duraklatmak modem kuyruk şişmesini (Bufferbloat) önleyip pingi sabit tutar.',
          'Pausing background downloads while gaming prevents router Bufferbloat and keeps ping steady.'
        ),
      },
      {
        ico: 'bot',
        tag: tr('Otomatik Kapsül', 'Auto-Capsule'),
        text: tr(
          'Otomatik Kapsül modunda oyun açıldığında ayarlar uygulanır, oyun kapandığında sisteminiz kendiliğinden eski hâline döner.',
          'In Auto-Capsule mode, tweaks apply when your game launches and revert automatically on exit.'
        ),
      },
      {
        ico: 'cpu',
        tag: tr('Anti-Cheat Güvenliği', 'Anti-Cheat Safe'),
        text: tr(
          'EcoQoS yalnızca arka plan yardımcılarına dokunur; Vanguard, EAC, BattlEye ve Discord/OBS her zaman korunur.',
          'EcoQoS only throttles background helpers; Vanguard, EAC, BattlEye, and Discord/OBS stay protected.'
        ),
      },
      {
        ico: 'refresh',
        tag: tr('DNS Önbelleği', 'DNS Cache Flush'),
        text: tr(
          'Sayfa açılış gecikmesi veya Event 1014 zaman aşımı gördüğünüzde DNS önbelleğini temizlemek anında taze çözümleme sağlar.',
          'Flushing DNS cache clears stale records immediately whenever you see slow lookups or Event 1014.'
        ),
      },
    ];

    const lastIdx = Array.isArray(state.lastScanTipIdx) ? state.lastScanTipIdx : [];
    const indices = tipPool.map((_, i) => i);
    for (let i = indices.length - 1; i > 0; i--) {
      const j = Math.floor(Math.random() * (i + 1));
      [indices[i], indices[j]] = [indices[j], indices[i]];
    }
    const fresh = indices.filter((i) => !lastIdx.includes(i));
    const pickedIdx = (fresh.length >= 3 ? fresh : indices).slice(0, 3);
    state.lastScanTipIdx = pickedIdx;
    const tipsHtml = pickedIdx
      .map((idx, pos) => {
        const tip = tipPool[idx];
        return `
          <div class="tool-scan-tip-card" style="--tip-delay:${pos * 90}ms">
            <div class="tool-scan-tip-head">
              <span class="tool-scan-tip-ico" aria-hidden="true">${ci(tip.ico)}</span>
              <span class="tool-scan-tip-tag">${escHtml(tip.tag)}</span>
            </div>
            <p class="tool-scan-tip-text">${escHtml(tip.text)}</p>
          </div>`;
      })
      .join('');

    stage.innerHTML = `
      <div class="tool-scan-shell" role="status" aria-live="polite">
        <div class="tool-scan-orb" aria-hidden="true">
          <span class="tool-scan-ring"></span>
          <span class="tool-scan-core">${ci(m.ico)}</span>
        </div>
        <div class="tool-scan-kicker">${escHtml(m.tag)}</div>
        <div class="tool-scan-title" id="toolScanTitle">${escHtml(m.title)}</div>
        <div class="tool-scan-sub" id="toolScanPhase">${escHtml(m.phases[0])}</div>
        <div class="tool-scan-bar-wrap">
          <div class="tool-scan-bar-meta">
            <span class="tool-scan-step-lbl" id="toolScanStepLbl">${tr('Derin tarama yürütülüyor', 'Running deep scan')}</span>
            <strong class="tool-scan-pct" id="toolScanPct">%0</strong>
          </div>
          <progress class="cosmic-scan-progress" id="toolScanProgress" max="100" value="0" aria-labelledby="toolScanTitle"></progress>
        </div>
        <div class="tool-scan-tips-grid">${tipsHtml}</div>
      </div>`;

    const barEl = $('#toolScanProgress');
    const pctEl = $('#toolScanPct');
    const phaseEl = $('#toolScanPhase');
    const stepLblEl = $('#toolScanStepLbl');
    const startedAt = performance.now();
    let rafId = 0;
    let cancelled = false;
    let done = false;

    const setPct = (val) => {
      const clamped = Math.max(0, Math.min(100, val));
      if (barEl) barEl.value = clamped;
      if (pctEl) pctEl.textContent = state.lang === 'en' ? `${Math.round(clamped)}%` : `%${Math.round(clamped)}`;
      if (phaseEl && m.phases.length) {
        const idx = clamped >= 100
          ? m.phases.length - 1
          : Math.min(m.phases.length - 1, Math.floor((clamped / 100) * m.phases.length));
        phaseEl.textContent = clamped >= 100
          ? tr('Tarama tamamlandı — sonuçlar açılıyor...', 'Scan complete — loading results...')
          : m.phases[idx];
      }
    };

    const tick = (now) => {
      if (cancelled || done) return;
      const elapsed = now - startedAt;
      // Smoothly progress 0 -> 96% across the minimum duration so the bar visibly fills
      const t = Math.min(1, elapsed / Math.max(800, minDurationMs));
      const eased = 1 - Math.pow(1 - t, 2.1);
      setPct(eased * 96);
      if (elapsed < minDurationMs) {
        rafId = requestAnimationFrame(tick);
      }
    };
    rafId = requestAnimationFrame(tick);

    return {
      cancel() {
        cancelled = true;
        if (rafId) cancelAnimationFrame(rafId);
      },
      async finish() {
        const remaining = minDurationMs - (performance.now() - startedAt);
        if (remaining > 0) {
          await new Promise((res) => setTimeout(res, remaining));
        }
        if (cancelled) return false;
        done = true;
        if (rafId) cancelAnimationFrame(rafId);
        setPct(100);
        if (stepLblEl) stepLblEl.textContent = tr('Tamamlandı ✓', 'Completed ✓');
        await new Promise((res) => setTimeout(res, 320));
        return !cancelled;
      },
    };
  }

  // ==================== 7 ADVANCED TOOLS ====================
  async function loadActiveTool() {
    const stage = $('#toolStageContent');
    const t = state.activeTool;
    const seq = (state.toolLoadSeq = (state.toolLoadSeq || 0) + 1);
    if (state.activeScanCtrl) {
      state.activeScanCtrl.cancel();
      state.activeScanCtrl = null;
    }
    $$('#toolsSubTabs .pill-tab').forEach((b) => b.classList.toggle('active', b.dataset.tool === t));
    if (state.activeView === 'tools') {
      const dockKey = t === 'stutter' ? 'errors' : 'tools';
      $$('.dock-btn').forEach((b) => b.classList.toggle('active', b.dataset.nav === dockKey));
    }

    if (t === 'specs') {
      const s = state.specs;
      if (!s) {
        state.activeScanCtrl = renderToolScanningState(stage, 'specs', 2500);
        return;
      }
      const rows = [
        [tr('İşlemci (CPU)', 'Processor (CPU)'), s.cpu_name],
        [tr('Ekran Kartı (GPU)', 'Graphics (GPU)'), s.gpu_name],
        [tr('Bellek (RAM)', 'Memory (RAM)'), s.ram_total],
        [tr('Anakart', 'Motherboard'), s.motherboard],
        ['BIOS', s.bios_version],
        ['DirectX', s.directx_version],
        [tr('İşletim Sistemi', 'Operating System'), s.os_version],
        [tr('Aktif Diskler', 'Drives'), state.drives.map((d) => `${d.letter} (${d.free_gb.toFixed(0)}/${d.total_gb.toFixed(0)} GB)`).join(' • ')],
      ];
      stage.innerHTML = `
        <div class="card-head">
          <h3 class="title-with-ico">${ci('cpu')} <span>${tr('Sistem Donanım Profili', 'System Hardware Profile')}</span></h3>
          <div class="hero-btn-group">
            <button type="button" class="btn-glass-pill violet" id="toolExportDiagBtn">${ci('copy')} ${tr('Teşhis Raporu Dışa Aktar', 'Export Diagnostic Report')}</button>
            <button type="button" class="btn-neon-primary" id="toolOpenAiHealthBtn">${ci('sparkle')} ${tr('AI Sağlık Çözüm Planı', 'AI Health Fix Plan')}</button>
          </div>
        </div>
        <div class="specs-grid">${rows.map(([k, v]) => `<div class="spec-tile"><div class="spec-k">${escHtml(k)}</div><div class="spec-v">${escHtml(v)}</div></div>`).join('')}</div>`;
      $('#toolOpenAiHealthBtn')?.addEventListener('click', () => openAiSolutionModal(null));
      $('#toolExportDiagBtn')?.addEventListener('click', () => openDiagnosticReportModal());
      return;
    }

    if (t === 'findings') {
      const findings = state.scan ? state.scan.findings : [];
      stage.innerHTML = `
        <div class="card-head">
          <h3 class="title-with-ico">${ci('radar')} <span>${tr('Tespit Edilen Eksikler & Fazlalıklar (AI Onaylı Otomatik Uygulama)', 'Detected Findings (AI Confirmed Auto-Fix)')}</span></h3>
          <button type="button" class="btn-neon-primary" id="toolFixAllBtn">${ci('sparkle')} ${tr('Tümünü AI ile Çöz', 'Auto-Fix All with AI')}</button>
        </div>
        <div class="findings-list" style="max-height:460px;">${findings.length ? findings.map(renderFindingRow).join('') : `<div class="muted">${tr('Tarama bekleniyor...', 'Waiting for scan...')}</div>`}</div>`;
      $('#toolFixAllBtn')?.addEventListener('click', () => openAiSolutionModal(null));
      return;
    }

    const scanDurationMs = t === 'stutter' ? 5000 : (t === 'storage' ? 3200 : (t === 'drivers' || t === 'integrity' ? 2400 : 1200));
    const scanCtrl = renderToolScanningState(stage, t, scanDurationMs);
    state.activeScanCtrl = scanCtrl;
    const isStale = () => state.toolLoadSeq !== seq;
    try {
      if (t === 'bloat') {
        const data = await apiGet('/api/tools/bloatware');
        if (!(await scanCtrl.finish()) || isStale()) return;
        state.devDisks = data.dev_disks || [];
        stage.innerHTML = `
          <div class="card-head">
            <h3 class="title-with-ico">${ci('bolt')} <span>${tr('Windows Arka Plan Yükleri (Suçlu Radarı)', 'Windows Background Loads (Process Radar)')}</span></h3>
            <button type="button" class="btn-glass-pill sm-pill" id="bloatOpenDevDisksBtn">${ci('disk')} ${tr('Geliştirici & AI Diskleri →', 'Dev & AI Disks →')}</button>
          </div>
          <div class="muted sm" style="margin:-6px 0 6px;">${tr('OEM yardımcı yazılımları, WebView2 ve arama indeksleyici kümelerinin anlık bellek/süreç yükü.', 'Live memory & process footprint of OEM helpers, WebView2, and indexing clusters.')}</div>
          <div class="specs-grid">${(data.villains || []).map((v) => {
            const vName = v.name || v.title || '';
            const vVal = v.value || (v.process_count ? `${v.process_count} ${tr('süreç', 'procs')} • ${Math.round(v.ram_mb || 0)} MB` : (v.status || '—'));
            const isClean = v.status === 'Temiz' || v.status === 'Clean' || v.process_count === 0;
            return `
            <div class="spec-tile">
              <div class="spec-k">${escHtml(vName)} <span class="badge-pill ${isClean ? 'ok' : 'warn'}">${escHtml(v.status || '')}</span></div>
              <div class="spec-v">${escHtml(vVal)}</div>
              <div class="task-meta">${escHtml(v.detail || '')}</div>
            </div>`;
          }).join('')}
          </div>`;
        $('#bloatOpenDevDisksBtn')?.addEventListener('click', () => {
          switchView('cleanup');
          openCleanupTab('devdisks', false);
        });
      } else if (t === 'optimizer') {
        const snap = await apiGet('/api/tools/optimizer');
        if (!(await scanCtrl.finish()) || isStale()) return;
        // Kapsül, Disk Temizleme ve Akıllı DNS sekmelerinde zaten yönetilen tekrarları ayıkla; yalnızca tekil ince ayarları göster
        const delegatedIds = new Set(['ai_power_plan', 'ai_game_mode', 'ai_game_dvr', 'ai_visual_fx', 'ai_temp_clean', 'ai_flush_dns']);
        const singleItems = (snap.items || []).filter((it) => !delegatedIds.has(it.opt_id));
        stage.innerHTML = `
          <div class="card-head">
            <h3 class="title-with-ico">${ci('sliders')} <span>${tr('Tekil Windows İnce Ayarları', 'Individual Windows Tweaks')}</span></h3>
            <span class="badge-pill cyan">${singleItems.length} ${tr('Tekil Ayar', 'Single Tweaks')}</span>
          </div>
          <div class="shortcut-strip">
            <div class="muted sm">
              ${tr(
                'Güç Planı, Oyun Modu, Game DVR ve Görsel Efektler Kapsüllerden; Önbellekler Disk Temizlemeden; DNS ayarları Akıllı DNS sekmesinden yönetilir.',
                'Power Plan, Game Mode, Game DVR & Visual FX live in Capsules; caches in Disk Cleanup; DNS in Smart DNS.'
              )}
            </div>
            <div class="hero-btn-group">
              <button type="button" class="btn-glass-pill sm-pill" data-jump-view="home">${ci('sparkle')} ${tr('Kapsüller', 'Capsules')}</button>
              <button type="button" class="btn-glass-pill sm-pill" data-jump-view="cleanup">${ci('disk')} ${tr('Disk Temizle', 'Disk Cleanup')}</button>
              <button type="button" class="btn-glass-pill sm-pill" data-jump-view="dns">${ci('globe')} ${tr('Akıllı DNS', 'Smart DNS')}</button>
            </div>
          </div>
          <div class="cleanup-list">${singleItems.map((it) => `
            <div class="task-row">
              <div class="task-copy">
                <div class="task-title">${escHtml(it.title)} <span class="badge-pill ${it.already_optimal ? 'ok' : 'warn'}">${it.already_optimal ? `${ci('check')} ${tr('Zaten Optimize', 'Already Optimal')}` : escHtml(it.current_state || it.current_value || '')}</span></div>
                <div class="task-meta">${escHtml(it.description || it.detail || '')}</div>
              </div>
              <div class="capsule-row-actions">
                <button type="button" class="btn-glass-pill sm-pill" data-preview-opt="${escHtml(it.opt_id)}">${ci('eye')} ${tr('Önizle', 'Dry-Run')}</button>
                ${!it.already_optimal && it.can_auto_apply ? `<button type="button" class="btn-glass-pill violet" data-apply-opt="${escHtml(it.opt_id)}">${tr('Uygula', 'Apply')}</button>` : ''}
              </div>
            </div>`).join('')}
          </div>`;
      } else if (t === 'thermal') {
        const data = await apiGet('/api/tools/thermal');
        if (!(await scanCtrl.finish()) || isStale()) return;
        const sn = data.snapshot;
        const tempBadge = (val) => {
          if (val == null) return `<span class="badge-pill">—</span>`;
          if (val >= 78) return `<span class="badge-pill danger">${tr('Sıcak', 'Hot')}</span>`;
          if (val >= 62) return `<span class="badge-pill warn">${tr('Ilık', 'Warm')}</span>`;
          return `<span class="badge-pill ok">${tr('Serin', 'Cool')}</span>`;
        };
        const tempColor = (val, fallback) => (val == null ? fallback : (val >= 78 ? '#fb7185' : (val >= 62 ? '#fbbf24' : fallback)));
        const tempPct = (val) => (val == null ? 0 : Math.max(4, Math.min(100, Math.round(val))));
        const isPassive = data.profile === 'Sessiz';
        const gpuTemp = sn.gpu_temp_c != null ? `${Math.round(sn.gpu_temp_c)} °C` : '—';
        const cpuTemp = sn.cpu_temp_c != null ? `${sn.cpu_is_live ? '' : '~'}${Math.round(sn.cpu_temp_c)} °C` : '—';
        const moboTemp = sn.mobo_temp_c != null ? `${sn.mobo_is_live ? '' : '~'}${Math.round(sn.mobo_temp_c)} °C` : '—';

        stage.innerHTML = `
          <div class="card-head">
            <h3 class="title-with-ico">${ci('thermometer')} <span>${tr('Canlı Termal İzleme (CPU • GPU • Anakart)', 'Live Thermal Monitor (CPU • GPU • Motherboard)')}</span></h3>
            <button type="button" class="btn-glass-pill sm-pill" id="rescanThermalBtn">${ci('refresh')} ${tr('Sensörleri Yenile', 'Refresh Sensors')}</button>
          </div>
          <div class="thermal-grid-3">
            <article class="thermal-card cpu">
              <div class="thermal-card-head">
                <span class="spec-k title-with-ico">${ci('cpu')} <span>${tr('İşlemci (CPU)', 'Processor (CPU)')}</span></span>
                <div class="hero-btn-group">
                  <span class="badge-pill ${sn.cpu_is_live ? 'cyan' : ''}">${sn.cpu_is_live ? tr('Canlı', 'Live') : tr('Tahmini', 'Est.')}</span>
                  ${tempBadge(sn.cpu_temp_c)}
                </div>
              </div>
              <div class="thermal-temp-big" style="color:${tempColor(sn.cpu_temp_c, '#38bdf8')}">${cpuTemp}</div>
              <div class="thermal-meter-track">
                <div class="thermal-meter-fill" style="width:${tempPct(sn.cpu_temp_c)}%;background:${tempColor(sn.cpu_temp_c, '#38bdf8')}"></div>
              </div>
              <div class="thermal-stat-list">
                <div class="thermal-stat-row">
                  <span class="thermal-stat-k">${tr('Kaynak', 'Source')}</span>
                  <span class="thermal-stat-v">${escHtml(sn.cpu_source || tr('Sistem Sensörü', 'System Sensor'))}</span>
                </div>
                <div class="thermal-stat-row">
                  <span class="thermal-stat-k">${tr('CPU Fanı', 'CPU Fan')}</span>
                  <span class="thermal-stat-v">${sn.cpu_fan_rpm ? `${sn.cpu_fan_rpm} RPM` : tr('BIOS Otomatik', 'BIOS Auto')}</span>
                </div>
              </div>
            </article>

            <article class="thermal-card gpu">
              <div class="thermal-card-head">
                <span class="spec-k title-with-ico">${ci('gamepad')} <span>${tr('Ekran Kartı (GPU)', 'Graphics Card (GPU)')}</span></span>
                <div class="hero-btn-group">
                  <span class="badge-pill ${sn.gpu_temp_c != null ? 'cyan' : ''}">${sn.gpu_temp_c != null ? tr('Canlı', 'Live') : tr('Yok', 'N/A')}</span>
                  ${tempBadge(sn.gpu_temp_c)}
                </div>
              </div>
              <div class="thermal-temp-big" style="color:${tempColor(sn.gpu_temp_c, '#c084fc')}">${gpuTemp}</div>
              <div class="thermal-meter-track">
                <div class="thermal-meter-fill" style="width:${tempPct(sn.gpu_temp_c)}%;background:${tempColor(sn.gpu_temp_c, '#c084fc')}"></div>
              </div>
              <div class="thermal-stat-list">
                <div class="thermal-stat-row">
                  <span class="thermal-stat-k">${tr('Model', 'Model')}</span>
                  <span class="thermal-stat-v">${escHtml(sn.gpu_name || tr('Ekran Kartı', 'Graphics Card'))}</span>
                </div>
                <div class="thermal-stat-row">
                  <span class="thermal-stat-k">${tr('Güç / Yük', 'Power / Load')}</span>
                  <span class="thermal-stat-v">${sn.gpu_power_w != null ? `${sn.gpu_power_w.toFixed(0)} W` : '—'} • ${sn.gpu_util_pct != null ? `%${sn.gpu_util_pct}` : '—'}</span>
                </div>
                <div class="thermal-stat-row">
                  <span class="thermal-stat-k">${tr('GPU Fan Devri', 'GPU Fan Speed')}</span>
                  <span class="thermal-stat-v">${sn.gpu_fan_pct != null ? `%${sn.gpu_fan_pct}` : tr('Sürücü Otomatik', 'Driver Auto')}</span>
                </div>
              </div>
            </article>

            <article class="thermal-card mobo">
              <div class="thermal-card-head">
                <span class="spec-k title-with-ico">${ci('sliders')} <span>${tr('Anakart (Motherboard)', 'Motherboard')}</span></span>
                <div class="hero-btn-group">
                  <span class="badge-pill ${sn.mobo_is_live ? 'cyan' : ''}">${sn.mobo_is_live ? tr('Canlı', 'Live') : tr('Tahmini', 'Est.')}</span>
                  ${tempBadge(sn.mobo_temp_c)}
                </div>
              </div>
              <div class="thermal-temp-big" style="color:${tempColor(sn.mobo_temp_c, '#34d399')}">${moboTemp}</div>
              <div class="thermal-meter-track">
                <div class="thermal-meter-fill" style="width:${tempPct(sn.mobo_temp_c)}%;background:${tempColor(sn.mobo_temp_c, '#34d399')}"></div>
              </div>
              <div class="thermal-stat-list">
                <div class="thermal-stat-row">
                  <span class="thermal-stat-k">${tr('Kaynak', 'Source')}</span>
                  <span class="thermal-stat-v">${escHtml(sn.mobo_source || tr('Sistem Sensörü', 'System Sensor'))}</span>
                </div>
                <div class="thermal-stat-row">
                  <span class="thermal-stat-k">${tr('Kasa Fanı', 'Case Fan')}</span>
                  <span class="thermal-stat-v">${sn.case_fan_rpm ? `${sn.case_fan_rpm} RPM` : tr('BIOS Otomatik', 'BIOS Auto')}</span>
                </div>
              </div>
            </article>
          </div>
          <div class="thermal-policy-box">
            <div>
              <div class="task-title">${ci('sliders')} <span>${tr('Windows Soğutma İlkesi (SYSCOOLPOL)', 'Windows Cooling Policy (SYSCOOLPOL)')}</span> <button type="button" class="help-q-btn" data-explain-topic="thermal_fan" title="${escHtml(tr("AI'ya sor", 'Ask AI'))}" aria-label="SYSCOOLPOL">?</button></div>
              <div class="task-meta">${tr('Anakart PWM fan eğrileri BIOS kontrolünde kalır; kapsüller bu ayarı değiştirmez. Buradan yalnızca Windows soğutma önceliğini seçebilirsiniz.', 'Motherboard PWM fan curves stay BIOS-controlled; capsules never change this. Toggle only the Windows Active/Passive cooling policy here.')}</div>
            </div>
            <div class="hero-btn-group">
              <button type="button" class="${!isPassive ? 'btn-neon-primary' : 'btn-glass-pill'}" data-fan-prof="Otomatik">${tr('Aktif (Varsayılan)', 'Active (Default)')}</button>
              <button type="button" class="${isPassive ? 'btn-neon-primary' : 'btn-glass-pill'}" data-fan-prof="Sessiz">${tr('Pasif (Sessiz)', 'Passive (Quiet)')}</button>
            </div>
          </div>`;
        $('#rescanThermalBtn')?.addEventListener('click', () => loadActiveTool());
      } else if (t === 'integrity') {
        const rep = await apiGet('/api/tools/integrity');
        if (!(await scanCtrl.finish()) || isStale()) return;
        if (rep.ok === false) throw new Error(rep.error || tr('Sistem bütünlüğü taraması başarısız oldu.', 'System integrity scan failed.'));
        const sum = rep.summary || {};
        const sevCls = sum.overall_severity === 'critical' ? 'critical' : (sum.overall_severity === 'warn' ? 'warn' : 'ok');
        const plainRows = (sum.plain_items || []).map((it) => {
          const bCls = it.severity === 'critical' ? 'danger' : (it.severity === 'warn' ? 'warn' : (it.severity === 'ok' ? 'ok' : 'cyan'));
          return `
            <div class="task-row">
              <div class="task-copy">
                <div class="task-title"><span class="badge-pill ${bCls}">${escHtml(it.category)}</span> ${escHtml(it.headline)}</div>
                <div class="task-meta">${escHtml(it.detail)}</div>
              </div>
            </div>`;
        }).join('');
        const techLines = Array.isArray(sum.technical_details) ? sum.technical_details : [];
        stage.innerHTML = `
          <div class="card-head">
            <h3 class="title-with-ico">${ci('shield-check')} <span>${tr('Windows Sistem Dosyaları Bütünlüğü', 'Windows System Files Integrity')}</span></h3>
            <div class="hero-btn-group">
              <button type="button" class="btn-glass-pill" id="rescanIntegrityBtn">${ci('refresh')} ${tr('Yeniden Tara', 'Rescan')}</button>
              <button type="button" class="btn-neon-primary" id="runSfcBtn">${ci('shield-check')} ${tr('Derin SFC /verifyonly', 'Run sfc /verifyonly')}</button>
            </div>
          </div>
          <div class="integrity-verdict-banner ${sevCls}">
            <div>
              <div class="integrity-verdict-title">${escHtml(sum.overall_title || tr('Bütünlük Raporu', 'Integrity Report'))}</div>
              <div class="integrity-verdict-sub">${escHtml(sum.overall_subtitle || '')}</div>
              ${sum.recommended_action ? `<div class="drv-official-hint">${ci('sparkle')} ${escHtml(sum.recommended_action)}</div>` : ''}
            </div>
            <span class="badge-pill ${sevCls === 'critical' ? 'danger' : sevCls}">%${Number(sum.score ?? 100)} ${tr('Bütünlük', 'Integrity')}</span>
          </div>
          <div class="specs-grid">
            <div class="spec-tile"><div class="spec-k">${tr('Sağlam Çekirdek Dosya', 'Healthy Core Files')}</div><div class="spec-v">${rep.healthy_files} / ${rep.checked_files}</div></div>
            <div class="spec-tile"><div class="spec-k">${tr('Eksik / Bozuk', 'Missing / Corrupt')}</div><div class="spec-v">${(rep.missing_files || []).length + (rep.corrupt_files || []).length}</div></div>
            <div class="spec-tile"><div class="spec-k">${tr('Kritik Servisler', 'Critical Services')}</div><div class="spec-v">${rep.healthy_services} / ${rep.total_services}</div></div>
            <div class="spec-tile"><div class="spec-k">${tr('CBS.log Uyarıları', 'CBS.log Warnings')}</div><div class="spec-v">${(rep.cbs_issues || []).length}</div></div>
          </div>
          <div class="cleanup-list" style="margin-top:12px;">${plainRows}</div>
          ${techLines.length ? `
            <details class="tech-details-box">
              <summary>▸ ${tr(`Teknik Detaylar (CBS.log & Ham SFC Çıktısı • ${techLines.length} kayıt)`, `Technical Details (CBS.log & Raw SFC Output • ${techLines.length} entries)`)}</summary>
              <pre class="tech-details-pre">${escHtml(techLines.join('\n'))}</pre>
            </details>` : ''}`;
        $('#rescanIntegrityBtn')?.addEventListener('click', () => loadActiveTool());
        $('#runSfcBtn')?.addEventListener('click', async () => {
          try {
            const r = await apiPost('/api/tools/sfc', {});
            toast(r.message || tr('SFC komutu çalıştırıldı.', 'SFC command launched.'), r.ok ? 'ok' : 'warn');
          } catch (err) {
            toast(tr(`SFC başlatılamadı: ${err.message}`, `Failed to start SFC: ${err.message}`), 'warn');
          }
        });
      } else if (t === 'drivers') {
        const rep = await apiGet('/api/tools/drivers');
        if (!(await scanCtrl.finish()) || isStale()) return;
        if (rep.ok === false) throw new Error(rep.error || tr('Sürücü taraması başarısız oldu.', 'Driver scan failed.'));
        stage.innerHTML = `
          <div class="card-head">
            <h3 class="title-with-ico">${ci('driver')} <span>${tr('Donanım Sürücüleri Güncellik Kontrolü', 'Hardware Drivers Freshness')}</span></h3>
            <div class="hero-btn-group">
              <span class="badge-pill ${rep.outdated_count > 0 ? 'danger' : 'ok'}">${rep.outdated_count} ${tr('Güncelleme / Eski', 'Update / Outdated')}</span>
              <span class="badge-pill warn">${rep.check_count || 0} ${tr('Kontrol', 'Check')}</span>
              <span class="badge-pill ok">${rep.uptodate_count} ${tr('Güncel', 'Up to Date')}</span>
              <button type="button" class="btn-glass-pill sm-pill" id="rescanDriversBtn">${ci('refresh')} ${tr('Yenile', 'Refresh')}</button>
            </div>
          </div>
          ${rep.verification_note ? `<div class="shortcut-strip" style="margin-bottom:10px;"><span class="muted sm">${ci('shield-check')} ${tr('Canlı Doğrulama:', 'Live Verification:')} <strong>${escHtml(rep.verification_note)}</strong></span><span class="muted sm">${tr('Windows dahili sürücüleri ve kararlı çevre birimleri yanlış alarm vermez.', 'Windows inbox & stable peripheral drivers will not trigger false alarms.')}</span></div>` : ''}
          ${rep.scan_warning ? `<div class="integrity-verdict-banner warn"><div class="integrity-verdict-sub">${ci('alert')} ${escHtml(rep.scan_warning)}</div></div>` : ''}
          <div class="cleanup-list">${(rep.drivers || []).slice(0, 40).map((d) => {
            const isUpd = Boolean(d.update_available);
            const needsAttn = isUpd || d.status === 'Eski' || d.status === 'Kontrol';
            const badgeCls = (isUpd || d.status === 'Eski') ? 'danger' : (d.status === 'Kontrol' ? 'warn' : 'ok');
            const stText = d.status_label || (d.status === 'Eski' ? tr('Eski', 'Outdated') : (d.status === 'Kontrol' ? tr('Kontrol', 'Check') : tr('Güncel', 'Up to Date')));
            const stExtra = isUpd && d.latest_version ? `v${d.latest_version}` : d.age_label;
            const btnCls = (isUpd || d.status === 'Eski') ? 'btn-neon-primary' : (d.status === 'Kontrol' ? 'btn-glass-pill violet' : 'btn-glass-pill');
            const btnLabel = isUpd
              ? `${tr('Resmi Güncellemeyi İndir', 'Download Official Update')} ${ci('external')}`
              : (needsAttn ? `${tr('Resmi Sayfayı Aç', 'Open Official Page')} ${ci('external')}` : `${tr('Resmi Kaynak', 'Official Source')} ${ci('external')}`);
            const verShow = d.display_version || d.version;
            return `
            <div class="task-row" style="${isUpd ? 'border-color:rgba(var(--accent-rgb),0.58);' : ''}">
              <div class="task-copy">
                <div class="task-title">
                  <span>${escHtml(d.device_name)}</span>
                  <span class="badge-pill ${badgeCls}">${escHtml(stText)}${stExtra ? ` (${escHtml(stExtra)})` : ''}</span>
                  <span class="badge-pill cyan">${escHtml(d.category || '')}</span>
                  ${d.check_source ? `<span class="badge-pill">${escHtml(d.check_source)}</span>` : ''}
                </div>
                <div class="task-meta">${escHtml(d.provider)} • v${escHtml(verShow)} • ${escHtml(d.driver_date)}${isUpd && d.latest_version ? ` → <strong>v${escHtml(d.latest_version)}</strong>` : ''}</div>
                ${d.official_label ? `<div class="drv-official-hint">${ci('link')} ${escHtml(d.official_label)}${d.official_hint ? ` — ${escHtml(d.official_hint)}` : ''}</div>` : ''}
              </div>
              <button type="button" class="${btnCls}" data-drv-provider="${escHtml(d.provider)}" data-drv-dev="${escHtml(d.device_name)}" data-drv-cat="${escHtml(d.category || '')}" data-drv-url="${escHtml(d.official_url || '')}" data-drv-label="${escHtml(d.official_label || '')}">${btnLabel}</button>
            </div>`;
          }).join('')}
          </div>`;
        $('#rescanDriversBtn')?.addEventListener('click', () => loadActiveTool());
      } else if (t === 'stutter') {
        const hours = Number(state.stutterHours || 168);
        const rep = await apiGet(`/api/tools/stutter?hours=${encodeURIComponent(hours)}`);
        if (!(await scanCtrl.finish()) || isStale()) return;
        state.stutterReport = rep;
        renderStutterAuditStage(stage, rep);
      } else if (t === 'startup') {
        const rep = await apiGet('/api/tools/startup');
        if (!(await scanCtrl.finish()) || isStale()) return;
        state.startupReport = rep;
        renderStartupManagerStage(stage, rep);
      } else if (t === 'storage') {
        const startPath = state.treemapPath || 'C:\\';
        const rep = await apiGet(`/api/tools/storage-radar?path=${encodeURIComponent(startPath)}`);
        if (!(await scanCtrl.finish()) || isStale()) return;
        state.storageRadar = rep;
        renderStorageRadarStage(stage, rep);
      }
    } catch (err) {
      scanCtrl?.cancel();
      if (!isStale()) {
        stage.innerHTML = `<div class="muted">${escHtml(err.message)}</div>`;
      }
    }
  }

  function renderStutterAuditStage(stage, rep) {
    if (!stage || !rep) return;
    const activeCat = state.stutterCat || 'all';
    const hours = Number(rep.window_hours || state.stutterHours || 168);
    const sevCls = rep.overall_severity === 'critical' ? 'critical' : (rep.overall_severity === 'warn' ? 'warn' : 'ok');
    const scoreBadgeCls = sevCls === 'critical' ? 'danger' : sevCls;
    const incidents = Array.isArray(rep.incidents) ? rep.incidents : [];
    const liveSignals = Array.isArray(rep.live_signals) ? rep.live_signals : [];
    const noiseItems = Array.isArray(rep.noise_summary) ? rep.noise_summary : [];

    const parseActionAttrs = (kind) => {
      if (!kind) return '';
      if (kind.startsWith('open_tool:')) return `data-ai-act="open_tool" data-ai-payload="${escHtml(kind.slice(10))}"`;
      if (kind.startsWith('nav:')) return `data-ai-act="nav" data-ai-payload="${escHtml(kind.slice(4))}"`;
      if (kind.startsWith('run_capsule:')) return `data-ai-act="run_capsule" data-ai-payload="${escHtml(kind.slice(12))}"`;
      if (kind === 'open_health_modal') return `data-ai-act="open_health_modal" data-ai-payload=""`;
      return '';
    };

    const catDefs = [
      ['all', tr('Tümü', 'All'), incidents.length],
      ['gpu', tr('GPU / Sürücü', 'GPU'), incidents.filter((i) => i.category === 'gpu').length],
      ['disk', tr('Disk / SSD', 'Disk'), incidents.filter((i) => i.category === 'disk').length],
      ['crash', tr('Çökme', 'Crashes'), incidents.filter((i) => i.category === 'crash').length],
      ['network', tr('Ağ & Ping', 'Network'), incidents.filter((i) => i.category === 'network').length],
      ['service', tr('Servis / Game Bar', 'Services'), incidents.filter((i) => i.category === 'service').length],
      ['power', tr('Güç / Termal', 'Power / Thermal'), incidents.filter((i) => i.category === 'power' || i.category === 'thermal').length],
    ].filter(([key, , cnt]) => key === 'all' || cnt > 0);

    const visibleIncidents = activeCat === 'all'
      ? incidents
      : incidents.filter((i) => (activeCat === 'power' ? (i.category === 'power' || i.category === 'thermal') : i.category === activeCat));

    const liveHtml = liveSignals.map((sig) => {
      const bCls = sig.severity === 'critical' ? 'danger' : (sig.severity === 'warn' ? 'warn' : 'ok');
      const bTxt = sig.severity === 'critical' ? tr('Kritik', 'Critical') : (sig.severity === 'warn' ? tr('Risk', 'Risk') : tr('Rahat', 'OK'));
      const actAttrs = parseActionAttrs(sig.action_kind);
      return `
        <div class="spec-tile stutter-live-tile ${escHtml(sig.severity)}">
          <div class="spec-k">${escHtml(sig.label)} <span class="badge-pill ${bCls}">${escHtml(bTxt)}</span></div>
          <div class="spec-v">${escHtml(sig.value)}</div>
          <div class="task-meta">${escHtml(sig.detail)}</div>
          ${actAttrs && sig.action_label ? `<div class="stutter-tile-act"><button type="button" class="btn-glass-pill sm-pill" ${actAttrs}>${escHtml(sig.action_label)}</button></div>` : ''}
        </div>`;
    }).join('');

    const incHtml = visibleIncidents.length
      ? visibleIncidents.map((inc) => {
          const bCls = inc.severity === 'critical' ? 'danger' : (inc.severity === 'warn' ? 'warn' : 'cyan');
          const sevLbl = inc.severity === 'critical' ? tr('Kritik', 'Critical') : (inc.severity === 'warn' ? tr('Uyarı', 'Warning') : tr('Bilgi', 'Info'));
          const samples = Array.isArray(inc.sample_messages) ? inc.sample_messages : [];
          return `
            <article class="stutter-incident-card ${escHtml(inc.severity)}">
              <div class="stutter-inc-top">
                <div class="stutter-inc-badges">
                  <span class="badge-pill ${bCls}">${escHtml(sevLbl)}</span>
                  <span class="badge-pill cyan">${escHtml(inc.category_label)}</span>
                  <span class="badge-pill">${escHtml(inc.log_name)} • Event ${Number(inc.event_id)}</span>
                  <span class="badge-pill">${tr(`×${inc.count} kez`, `×${inc.count}`)} • ${escHtml(inc.last_seen)}</span>
                </div>
                <button type="button" class="${inc.severity === 'critical' ? 'btn-neon-primary' : 'btn-glass-pill violet'} sm-pill" data-inspect-incident="${escHtml(inc.incident_id)}">${ci('sparkle')} ${tr('İncele & AI Çözüm', 'Inspect & AI Fix')}</button>
              </div>
              <div class="stutter-inc-title">${escHtml(inc.title)}</div>
              <div class="stutter-inc-cause">${escHtml(inc.plain_cause)}</div>
              <div class="drv-official-hint">${ci('bolt')} <strong>${tr('Önerilen Çözüm:', 'Recommended Fix:')}</strong> ${escHtml(inc.fix_hint)}</div>
              ${samples.length ? `
                <details class="stutter-details">
                  <summary>${tr(`Ham Windows Olay Kaydını Göster (${samples.length} örnek • ${inc.provider})`, `Show Raw Windows Event Entry (${samples.length} sample(s) • ${inc.provider})`)}</summary>
                  <div class="stutter-details-body">
                    <pre class="tech-details-pre" role="region" aria-label="${escHtml(tr('Ham olay kaydı', 'Raw event log'))}" tabindex="0"><code>${escHtml(samples.join('\n\n'))}</code></pre>
                  </div>
                </details>` : ''}
            </article>`;
        }).join('')
      : `<div class="backup-empty-card"><div class="title-with-ico">${ci('shield-check')} <strong>${tr('Bu filtrede kasma veya çökme kaydı bulunmadı', 'No stutter or crash events in this filter')}</strong></div><p>${tr('Windows olay günlüğü bu kategori için temiz görünüyor.', 'Windows Event Logs look clean for this category.')}</p></div>`;

    const noiseHtml = noiseItems.length
      ? `
        <details class="stutter-details stutter-noise-box">
          <summary>${tr(`🛡 ${rep.noise_filtered_count} adet zararsız Windows gürültüsü otomatik ayıklandı (detay)`, `🛡 Automatically filtered ${rep.noise_filtered_count} benign Windows noise event(s) (details)`)}</summary>
          <div class="stutter-details-body">
            <p class="task-meta">${tr('DistributedCOM 10016 gibi kayıtlar Microsoft tarafından zararsız olarak belgelenmiştir; yanlış alarm oluşturmaması için ana skordan çıkarılmıştır.', 'Entries like DistributedCOM 10016 are documented by Microsoft as benign and excluded from your stability score.')}</p>
            <ul class="stutter-noise-list">
              ${noiseItems.map((n) => `<li><code>Event ${Number(n.event_id)}</code> — ${escHtml(n.title)} (×${Number(n.count)} • ${escHtml(n.last_seen)})</li>`).join('')}
            </ul>
          </div>
        </details>`
      : '';

    stage.innerHTML = `
      <div class="card-head">
        <h3 class="title-with-ico">${ci('radar')} <span>${tr('Windows Hata & Olay Görüntüleme Merkezi', 'Windows Error & Event Log Center')}</span></h3>
        <div class="hero-btn-group">
          ${[
            [24, tr('24 Saat', '24h')],
            [72, tr('3 Gün', '3 Days')],
            [168, tr('7 Gün', '7 Days')],
          ].map(([h, lbl]) => `<button type="button" class="${hours === h ? 'btn-neon-primary' : 'btn-glass-pill'} sm-pill" data-stutter-hours="${h}">${lbl}</button>`).join('')}
          <button type="button" class="btn-glass-pill violet sm-pill" id="stutterExportDiagBtn">${ci('copy')} ${tr('Raporu Dışa Aktar', 'Export Report')}</button>
          <button type="button" class="btn-glass-pill sm-pill" id="rescanStutterBtn">${ci('refresh')} ${tr('Yeniden Tara', 'Rescan')}</button>
        </div>
      </div>

      <div class="integrity-verdict-banner ${sevCls}">
        <div>
          <div class="integrity-verdict-title">${escHtml(rep.verdict_title)}</div>
          <div class="integrity-verdict-sub">${escHtml(rep.verdict_subtitle)}</div>
        </div>
        <div class="stutter-score-cluster">
          <span class="badge-pill ${scoreBadgeCls}">%${Number(rep.stability_score)} ${tr('Stabilite', 'Stability')}</span>
          <span class="badge-pill">${escHtml(rep.scanned_at)}</span>
        </div>
      </div>

      <div class="specs-grid stutter-live-grid">${liveHtml}</div>

      <search class="stutter-filter-bar" aria-label="${escHtml(tr('Olay kategorisi filtresi', 'Event category filter'))}">
        <div class="stutter-cat-pills">
          ${catDefs.map(([key, lbl, cnt]) => `<button type="button" class="pill-tab sm ${activeCat === key ? 'active' : ''}" data-stutter-cat="${key}">${escHtml(lbl)} <span class="stutter-cat-cnt">${cnt}</span></button>`).join('')}
        </div>
        <span class="muted sm">${tr(`${rep.total_events_inspected} olay tarandı`, `${rep.total_events_inspected} events inspected`)}</span>
      </search>

      <section class="stutter-incident-list" aria-label="${escHtml(tr('Tespit edilen takılma ve çökme olayları', 'Detected stutter and crash incidents'))}">
        ${incHtml}
      </section>

      ${noiseHtml}
    `;

    $('#rescanStutterBtn')?.addEventListener('click', () => loadActiveTool());
    $('#stutterExportDiagBtn')?.addEventListener('click', () => openDiagnosticReportModal());
    stage.querySelectorAll('[data-stutter-hours]').forEach((b) => {
      b.addEventListener('click', () => {
        state.stutterHours = Number(b.dataset.stutterHours || 168);
        loadActiveTool();
      });
    });
    stage.querySelectorAll('[data-stutter-cat]').forEach((b) => {
      b.addEventListener('click', () => {
        state.stutterCat = b.dataset.stutterCat || 'all';
        renderStutterAuditStage(stage, rep);
      });
    });
    stage.querySelectorAll('[data-inspect-incident]').forEach((b) => {
      b.addEventListener('click', () => {
        const id = b.dataset.inspectIncident;
        const inc = incidents.find((x) => x.incident_id === id);
        if (inc) openErrorAiModal(inc);
      });
    });
  }

  function buildErrorFixOptions(inc) {
    const cat = String(inc.category || '').toLowerCase();
    const isGameBar = String(inc.incident_id || '').includes('gamebar')
      || String(inc.title || '').toLowerCase().includes('game bar');
    const isVss = String(inc.incident_id || '').includes('vss');

    if (cat === 'gpu') {
      return [
        {
          id: 'open_drivers',
          checked: true,
          title: tr('Ekran Kartı Sürücüsünü Resmi Kaynaktan Kontrol Et', 'Check GPU Driver from Official Vendor'),
          desc: tr('Sürücüler panelini açarak güncel NVIDIA/AMD/Intel sürücüsüne tek tıkla ulaşır.', 'Opens the Drivers panel to grab the latest official GPU driver.'),
          safety: tr('Salt-okunur inceleme — güvenli', 'Read-only check — safe'),
        },
        {
          id: 'fan_perf',
          checked: true,
          title: tr("Soğutma Profilini 'Performans' Moduna Al", "Switch Cooling Profile to 'Performance'"),
          desc: tr('Termal kaynaklı GPU sürücü sıfırlamalarını (TDR) önlemek için aktif soğutma uygular.', 'Applies active cooling to prevent thermal-induced GPU TDR resets.'),
          safety: tr('%100 Geri Alınabilir', '100% Reversible'),
        },
        {
          id: 'capsule_gaming',
          checked: false,
          title: tr('Oyun Kapsülünü Başlat (Otomatik Yedekli)', 'Launch Gaming Capsule (Auto-Snapshot)'),
          desc: tr('Yüksek Performans güç planı, Oyun Modu ve Game DVR kapatma ile kararlılık sağlar.', 'Enables High Performance power, Game Mode, and disables Game DVR.'),
          safety: tr('İşlem öncesi BackupSnapshot alınır', 'BackupSnapshot saved before changes'),
        },
      ];
    }

    if (cat === 'crash') {
      return [
        {
          id: 'sfc_verify',
          checked: true,
          title: tr('Windows Sistem Dosyalarını Doğrula (sfc /verifyonly)', 'Verify Windows System Files (sfc /verifyonly)'),
          desc: tr('Uygulama çökmelerine neden olan bozuk veya eksik sistem DLL dosyalarını salt-okunur tarar.', 'Scans for corrupt or missing Windows DLLs in read-only mode.'),
          safety: tr('Salt-okunur doğrulama — sıfır risk', 'Read-only verification — zero risk'),
        },
        {
          id: 'ram_trim',
          checked: true,
          title: tr('Arka Plan RAM & Bellek Baskısını Rahatlat', 'Trim Background RAM & Memory Pressure'),
          desc: tr('Yoğun bellek kullanan arka plan süreçlerini güvenli Win32 yöntemiyle sıkıştırır.', 'Safely trims background memory working sets via Win32.'),
          safety: tr('Uygulamaları kapatmaz — %100 güvenli', 'Does not close apps — 100% safe'),
        },
        {
          id: 'open_drivers',
          checked: false,
          title: tr('Donanım Sürücülerini Kontrol Et', 'Check Hardware Drivers'),
          desc: tr('Sürücü çakışması ihtimaline karşı Sürücüler sekmesini açar.', 'Opens Hardware Drivers to spot outdated drivers.'),
          safety: tr('Salt-okunur inceleme', 'Read-only inspection'),
        },
      ];
    }

    if (cat === 'network') {
      return [
        {
          id: 'flush_dns',
          checked: true,
          title: tr('Windows DNS Önbelleğini Hemen Temizle', 'Flush Windows DNS Resolver Cache'),
          desc: tr('Zaman aşımına uğrayan eski DNS kayıtlarını sıfırlayarak anında taze çözümleme sağlar.', 'Clears stale timed-out DNS entries for instant fresh lookups.'),
          safety: tr('Anlık ve %100 güvenli', 'Instant & 100% safe'),
        },
        {
          id: 'open_dns',
          checked: true,
          title: tr('Akıllı DNS & Bağlantı Kalitesi Testini Aç', 'Open Smart DNS & Connection Quality Test'),
          desc: tr('En hızlı DNS sunucusunu canlı ms + Bufferbloat testiyle bulup tek tıkla uygular.', 'Benchmarks DNS servers + Bufferbloat and applies the fastest one.'),
          safety: tr('Değişiklik öncesi DNS yedeği alınır', 'DNS snapshot saved automatically'),
        },
        {
          id: 'low_latency',
          checked: false,
          title: tr('TCP/IP Düşük Gecikme Modunu Uygula', 'Apply TCP/IP Low-Latency Mode'),
          desc: tr('Nagle/ACK gecikmesini ve MMCSS ağ kısıtlamasını kapatarak ping dalgalanmasını azaltır.', 'Optimizes TcpAckFrequency, TCPNoDelay & MMCSS throttling.'),
          safety: tr('4 kayıt anahtarı BackupSnapshot yedeğine alınır', 'All 4 registry keys backed up to Snapshot'),
        },
      ];
    }

    if (cat === 'disk' || isVss) {
      return [
        {
          id: 'open_cleanup',
          checked: true,
          title: tr('C: Disk Temizleme Merkezini Aç (Geri Alınabilir)', 'Open C: Disk Cleanup Center (Undoable)'),
          desc: tr('SSD boş alanını artırarak yazma kuyruğu takılmalarını ve VSS hatalarını giderir.', 'Reclaims SSD headroom to prevent write-queue stalls and VSS errors.'),
          safety: tr('Belgelerim korunur • 1-Tık Geri Al kasalı', 'Documents protected • 1-Click Undo vault'),
        },
        {
          id: 'sfc_verify',
          checked: true,
          title: tr('Sistem Dosyalarını Doğrula (sfc /verifyonly)', 'Verify System Files (sfc /verifyonly)'),
          desc: tr('Disk I/O sonrası olası sistem dosyası tutarsızlıklarını salt-okunur kontrol eder.', 'Checks for any file inconsistencies in read-only mode.'),
          safety: tr('Salt-okunur doğrulama', 'Read-only verification'),
        },
        {
          id: 'open_integrity',
          checked: false,
          title: tr('Sistem Bütünlüğü Panelini İncele', 'Open System Integrity Panel'),
          desc: tr('Çekirdek dosya, servis ve CBS.log raporunu ayrıntılı gösterir.', 'Shows core files, services, and CBS.log details.'),
          safety: tr('Salt-okunur inceleme', 'Read-only check'),
        },
      ];
    }

    if (isGameBar) {
      return [
        {
          id: 'disable_game_dvr',
          checked: true,
          title: tr('Xbox Game DVR Arka Plan Kaydını Kapat (Otomatik Yedekli)', 'Disable Xbox Game DVR Background Capture (Backed Up)'),
          desc: tr('Game Bar DCOM 10010 zaman aşımı döngüsünü durdurur ve oyun içi mikro takılmaları azaltır.', 'Stops the Game Bar DCOM 10010 timeout loop and reduces gaming micro-stutter.'),
          safety: tr('Yedek & Geri Al ile tek tıkla geri döner', 'Reversible in 1 click via Backup & Revert'),
        },
        {
          id: 'capsule_gaming',
          checked: false,
          title: tr('Oyun Kapsülünü Başlat (Tam Oyun Modu)', 'Launch Gaming Capsule (Full Gaming Mode)'),
          desc: tr('Yüksek Performans güç planı + Oyun Modu + Game DVR kapatma + DNS tazeleme uygular.', 'Applies High Performance power, Game Mode, DVR off & DNS flush.'),
          safety: tr('İşlem öncesi BackupSnapshot kaydedilir', 'Automatic BackupSnapshot saved first'),
        },
        {
          id: 'open_integrity',
          checked: false,
          title: tr('Sistem Bütünlüğü & Servisleri Kontrol Et', 'Inspect System Integrity & Services'),
          desc: tr('Temel Windows servislerinin sağlığını doğrular.', 'Verifies health of core Windows services.'),
          safety: tr('Salt-okunur inceleme', 'Read-only check'),
        },
      ];
    }

    if (cat === 'power' || cat === 'thermal') {
      return [
        {
          id: 'fan_perf',
          checked: true,
          title: tr("Soğutma Profilini 'Performans' Moduna Al", "Switch Cooling Profile to 'Performance'"),
          desc: tr('Aşırı ısınma kaynaklı frekans düşüşlerini ve ani kapanmaları önlemeye yardımcı olur.', 'Helps prevent thermal throttling and heat-induced shutdowns.'),
          safety: tr('%100 Geri Alınabilir', '100% Reversible'),
        },
        {
          id: 'open_thermal',
          checked: true,
          title: tr('Canlı Isı & Fan Eğrilerini Aç', 'Open Live Thermal & Fan Curves'),
          desc: tr('CPU, GPU ve anakart sıcaklıklarını anlık izlemenizi sağlar.', 'Lets you monitor live CPU, GPU, and motherboard temps.'),
          safety: tr('Salt-okunur inceleme', 'Read-only monitoring'),
        },
        {
          id: 'sfc_verify',
          checked: false,
          title: tr('Windows Sistem Dosyalarını Doğrula (sfc /verifyonly)', 'Verify System Files (sfc /verifyonly)'),
          desc: tr('Ani kapanma sonrası sistem dosyalarında bozulma olup olmadığını kontrol eder.', 'Checks whether unexpected shutdowns damaged core OS files.'),
          safety: tr('Salt-okunur doğrulama', 'Read-only verification'),
        },
      ];
    }

    // Default: Background Services / DCOM
    return [
      {
        id: 'startup_opt',
        checked: true,
        title: tr('Gereksiz Başlangıç & Arka Plan Kayıtlarını Optimize Et', 'Optimize Non-Essential Startup Entries'),
        desc: tr('Defender ve sürücüleri koruyarak hatalı/gereksiz arka plan başlatıcılarını yedeğe alarak kapatır.', 'Safely disables non-essential startup entries while protecting Defender & drivers.'),
        safety: tr('BackupSnapshot ile %100 geri alınabilir', '100% reversible via BackupSnapshot'),
      },
      {
        id: 'open_bloat',
        checked: false,
        title: tr('Bloatware & Arka Plan Servislerini İncele', 'Inspect Bloatware & Background Services'),
        desc: tr('Arka planda çalışan yardımcı kümelerini ve bellek tüketimlerini gösterir.', 'Shows active helper clusters and memory usage.'),
        safety: tr('Salt-okunur inceleme', 'Read-only check'),
      },
      {
        id: 'sfc_verify',
        checked: false,
        title: tr('Sistem Dosyalarını Doğrula (sfc /verifyonly)', 'Verify System Files (sfc /verifyonly)'),
        desc: tr('Hata veren Windows servis bileşenlerini salt-okunur denetler.', 'Checks failing Windows service components in read-only mode.'),
        safety: tr('Salt-okunur doğrulama', 'Read-only verification'),
      },
    ];
  }

  function openErrorAiModal(inc) {
    const dlg = $('#aiModal');
    const stream = $('#aiModalStream');
    const approveBtn = $('#aiModalApproveBtn');
    const cancelBtn = $('#aiModalCancelBtn');
    const promptEl = $('#aiModalPrompt');
    const titleEl = $('#aiModalTitle');
    const subEl = $('#aiModalSub');
    const scoreEl = $('#aiModalScore');
    if (!dlg || !stream) return;

    const sevLbl = inc.severity === 'critical'
      ? tr('KRİTİK', 'CRITICAL')
      : (inc.severity === 'warn' ? tr('UYARI', 'WARNING') : tr('BİLGİ', 'INFO'));

    if (titleEl) titleEl.textContent = tr('Core Optimizer AI • Hata İnceleme & Çözüm', 'Core Optimizer AI • Error Diagnosis & Fix');
    if (subEl) subEl.textContent = `${inc.category_label} • ${inc.log_name} Event ${inc.event_id} • ${tr(`×${inc.count} kez`, `×${inc.count}`)} • ${inc.last_seen}`;
    if (scoreEl) scoreEl.textContent = sevLbl;

    stream.innerHTML = '';
    approveBtn.disabled = false;
    approveBtn.innerHTML = `${ci('sparkle')} ${tr('Seçili Çözümleri Uygula', 'Apply Selected Solutions')}`;
    cancelBtn.textContent = tr('Kapat', 'Close');
    promptEl.textContent = tr('Uygulamak istediğiniz çözüm seçeneklerini işaretleyip onaylayın:', 'Select the solution options you want to run:');

    const addModalBubble = (sender, text, isUser = false, typewriter = false) => {
      const b = document.createElement('div');
      b.className = `chat-bubble ${isUser ? 'user' : ''}`;
      b.style.maxWidth = '100%';
      b.innerHTML = `<div class="chat-sender">${isUser ? '' : `${ci('sparkle')} `}${escHtml(stripLeadingIcon(sender))}</div><div class="chat-text"></div>`;
      stream.appendChild(b);
      const tEl = b.querySelector('.chat-text');
      if (!typewriter || state.motionPaused) {
        tEl.textContent = text;
        stream.scrollTop = stream.scrollHeight;
      } else {
        let i = 0;
        const tick = () => {
          if (!dlg.open) return;
          i = Math.min(text.length, i + 16);
          tEl.textContent = text.slice(0, i);
          stream.scrollTop = stream.scrollHeight;
          if (i < text.length) setTimeout(tick, 12);
        };
        tick();
      }
      return tEl;
    };

    const sampleLine = Array.isArray(inc.sample_messages) && inc.sample_messages.length
      ? `\n\n${tr('Son Olay Özeti:', 'Latest Event Excerpt:')}\n${inc.sample_messages[0].slice(0, 220)}`
      : '';

    const diagnosisText = tr(
      `Bu Windows olay kaydını inceledim:\n\n• Olay: ${inc.title}\n• Kaynak: ${inc.provider} (${inc.log_name} • Event ${inc.event_id})\n• Sıklık: ×${inc.count} kez (Son görülme: ${inc.last_seen})\n\n🔍 Kök Neden:\n${inc.plain_cause}\n\n⚡ Öneri:\n${inc.fix_hint}${sampleLine}\n\nAşağıdan senin için hazırladığım güvenli çözüm seçeneklerini seçip tek tıkla uygulayabilirsin:`,
      `I inspected this Windows event entry:\n\n• Event: ${inc.title}\n• Source: ${inc.provider} (${inc.log_name} • Event ${inc.event_id})\n• Frequency: ×${inc.count} (Last seen: ${inc.last_seen})\n\n🔍 Root Cause:\n${inc.plain_cause}\n\n⚡ Recommendation:\n${inc.fix_hint}${sampleLine}\n\nChoose any of the safe solutions below and apply them in one click:`
    );

    dlg.showModal();
    addModalBubble('Core Optimizer AI', diagnosisText, false, true);

    const options = buildErrorFixOptions(inc);
    const listDiv = document.createElement('div');
    listDiv.className = 'task-list';
    listDiv.style.maxHeight = '240px';
    listDiv.innerHTML = options
      .map((opt, idx) => `
        <label class="task-row">
          <input type="checkbox" class="neon-check modal-err-opt" value="${escHtml(opt.id)}" ${opt.checked ? 'checked' : ''}>
          <div class="task-copy">
            <div class="task-title">${idx + 1}. ${escHtml(opt.title)}</div>
            <div class="task-meta">${escHtml(opt.desc)}</div>
            <div class="muted sm" style="color:var(--accent-soft);">${escHtml(opt.safety)}</div>
          </div>
        </label>`)
      .join('');
    stream.appendChild(listDiv);

    approveBtn.onclick = async () => {
      const chosen = Array.from(stream.querySelectorAll('.modal-err-opt:checked')).map((c) => c.value);
      if (!chosen.length) {
        toast(tr('En az bir çözüm seçeneği işaretleyin.', 'Select at least one solution option.'), 'warn');
        return;
      }

      approveBtn.disabled = true;
      approveBtn.innerHTML = `${ci('refresh')} ${tr('Çözümler Uygulanıyor...', 'Applying Solutions...')}`;
      addModalBubble(
        tr('Sen', 'You'),
        tr(`Seçtiğim ${chosen.length} çözüm adımını uygula.`, `Run my ${chosen.length} selected solution step(s).`),
        true
      );
      const logEl = addModalBubble('Core Optimizer AI', tr('Çözüm adımları yürütülüyor...', 'Executing solution steps...'));

      const lines = [];
      let pendingNav = null;

      for (let i = 0; i < chosen.length; i++) {
        const oid = chosen[i];
        const meta = options.find((o) => o.id === oid);
        lines.push(`[${i + 1}/${chosen.length}] ${meta ? meta.title : oid}...`);
        logEl.textContent = lines.join('\n');
        stream.scrollTop = stream.scrollHeight;

        try {
          if (oid === 'sfc_verify') {
            const r = await apiPost('/api/tools/sfc', {});
            lines.push(`   ${r.ok ? '✓' : '⚠'} ${r.message || tr('SFC doğrulaması başlatıldı.', 'SFC verification started.')}`);
          } else if (oid === 'ram_trim') {
            const r = await apiPost('/api/findings/execute', { rec_id: 'find_ram_high' });
            if (r.backups) state.backups = r.backups;
            lines.push(`   ${r.ok ? '✓' : '⚠'} ${r.message || tr('RAM rahatlatma tamamlandı.', 'RAM trim finished.')}`);
          } else if (oid === 'startup_opt') {
            const r = await apiPost('/api/findings/execute', { rec_id: 'find_startup' });
            if (r.backups) state.backups = r.backups;
            lines.push(`   ${r.ok ? '✓' : '⚠'} ${r.message || tr('Başlangıç optimizasyonu tamamlandı.', 'Startup optimization finished.')}`);
          } else if (oid === 'disable_game_dvr') {
            const r = await apiPost('/api/tools/optimizer/apply', { opt_id: 'ai_game_dvr' });
            if (r.backups) state.backups = r.backups;
            lines.push(`   ${r.ok ? '✓' : '⚠'} ${r.message || tr('Xbox Game DVR kapatıldı.', 'Xbox Game DVR disabled.')}`);
          } else if (oid === 'fan_perf') {
            const r = await apiPost('/api/tools/fan-profile', { profile: 'Performans' });
            lines.push(`   ${r.ok ? '✓' : '⚠'} ${r.message || tr('Performans soğutma profili uygulandı.', 'Performance cooling profile applied.')}`);
          } else if (oid === 'flush_dns') {
            const r = await apiPost('/api/dns/flush', {});
            lines.push(`   ${r.ok ? '✓' : '⚠'} ${r.message || tr('DNS önbelleği temizlendi.', 'DNS cache flushed.')}`);
          } else if (oid === 'low_latency') {
            const r = await apiPost('/api/network/latency/apply', {});
            if (r.status) state.netLatencyStatus = r.status;
            if (r.backups) state.backups = r.backups;
            lines.push(`   ${r.ok ? '✓' : '⚠'} ${r.message || tr('TCP/IP Düşük Gecikme Modu uygulandı.', 'TCP/IP Low-Latency Mode applied.')}`);
          } else if (oid === 'capsule_gaming') {
            const r = await apiPost('/api/capsule/run', { capsule_id: 'gaming' });
            if (r.backups) state.backups = r.backups;
            if (r.active_capsule_id) state.activeCapsuleId = r.active_capsule_id;
            lines.push(`   ${r.ok !== false ? '✓' : '⚠'} ${r.message || tr('Oyun Kapsülü başlatıldı (otomatik yedekli).', 'Gaming Capsule launched (auto-backed up).')}`);
          } else if (oid === 'open_drivers') {
            pendingNav = { type: 'tool', target: 'drivers' };
            lines.push(`   → ${tr('Donanım Sürücüleri paneli hazırlanıyor...', 'Opening Hardware Drivers panel...')}`);
          } else if (oid === 'open_thermal') {
            pendingNav = { type: 'tool', target: 'thermal' };
            lines.push(`   → ${tr('Isı & Fan paneli hazırlanıyor...', 'Opening Thermal & Fan panel...')}`);
          } else if (oid === 'open_integrity') {
            pendingNav = { type: 'tool', target: 'integrity' };
            lines.push(`   → ${tr('Sistem Bütünlüğü paneli hazırlanıyor...', 'Opening System Integrity panel...')}`);
          } else if (oid === 'open_bloat') {
            pendingNav = { type: 'tool', target: 'bloat' };
            lines.push(`   → ${tr('Bloatware & Disk paneli hazırlanıyor...', 'Opening Bloatware & Disk panel...')}`);
          } else if (oid === 'open_dns') {
            pendingNav = { type: 'view', target: 'dns' };
            lines.push(`   → ${tr('Akıllı DNS & Bağlantı Kalitesi ekranı hazırlanıyor...', 'Opening Smart DNS & Connection Quality...')}`);
          } else if (oid === 'open_cleanup') {
            pendingNav = { type: 'view', target: 'cleanup' };
            lines.push(`   → ${tr('C: Disk Temizleme ekranı hazırlanıyor...', 'Opening C: Disk Cleanup...')}`);
          } else if (oid === 'open_backups') {
            pendingNav = { type: 'view', target: 'backups' };
            lines.push(`   → ${tr('Yedek & Geri Al ekranı hazırlanıyor...', 'Opening Backup & Revert...')}`);
          }
        } catch (err) {
          lines.push(`   ⚠ ${err.message}`);
        }
        logEl.textContent = lines.join('\n');
        stream.scrollTop = stream.scrollHeight;
      }

      renderBackups();
      renderHome();

      addModalBubble(
        'Core Optimizer AI',
        pendingNav
          ? tr(
              'Seçtiğin adımlar tamamlandı! İlgili panele geçmek için alttaki butona tıklayabilir veya bu pencereyi kapatabilirsin.',
              'Selected steps finished! Click below to jump to the target panel or close this dialog.'
            )
          : tr(
              'Tüm seçili çözüm adımları güvenle uygulandı! Yapılan sistem değişiklikleri Yedek & Geri Al merkezinden tek tıkla geri alınabilir.',
              'All selected fixes were safely applied! System changes can be reverted in 1 click from Backup & Revert.'
            )
      );

      approveBtn.disabled = false;
      if (pendingNav) {
        approveBtn.innerHTML = `${ci('chevron-right')} ${tr('İlgili Panele Git', 'Open Target Panel')}`;
        approveBtn.onclick = () => {
          dlg.close();
          if (pendingNav.type === 'tool') {
            state.activeTool = pendingNav.target;
            switchView('tools');
          } else {
            switchView(pendingNav.target);
          }
        };
      } else {
        approveBtn.innerHTML = `${ci('check')} ${tr('Tamamlandı • Kapat', 'Done • Close')}`;
        approveBtn.onclick = () => dlg.close();
      }
      toast(tr('AI hata çözüm adımları tamamlandı.', 'AI error solution steps completed.'), 'ok');
    };
  }

  async function copyTextSafe(text) {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      await navigator.clipboard.writeText(text);
      return;
    }
    const ta = document.createElement('textarea');
    ta.value = text;
    ta.style.position = 'fixed';
    ta.style.opacity = '0';
    document.body.appendChild(ta);
    ta.select();
    document.execCommand('copy');
    ta.remove();
  }

  async function openDiagnosticReportModal() {
    const dlg = $('#diagReportModal');
    if (!dlg) return;
    const pre = $('#diagReportPreview');
    const metaEl = $('#diagReportMeta');
    const copyBtn = $('#diagCopyBtn');
    const saveBtn = $('#diagSaveFileBtn');
    const saveBox = $('#diagSaveResultBox');

    $('#diagReportTitle').textContent = tr('Paylaşılabilir Sistem & Hata Teşhis Raporu', 'Shareable System & Diagnostics Report');
    $('#diagReportSub').textContent = tr(
      'Forum veya teknik destek için hazır Markdown özeti (kişisel veriler otomatik maskelenir)',
      'Forum & tech-support ready Markdown summary (personal identifiers automatically redacted)'
    );
    $('#diagPrivacyText').textContent = tr(
      'Kullanıcı adı, PC adı, yerel IP, e-posta ve Windows SID otomatik olarak maskelendi.',
      'Windows username, hostname, private LAN IP, email & SID are automatically redacted.'
    );
    $('#diagCopyTxt').textContent = tr('Panoya Kopyala (Markdown)', 'Copy Markdown');
    $('#diagSaveFileTxt').textContent = tr('.md Olarak Kaydet', 'Save as .md');

    if (pre) pre.textContent = tr('Donanım, SSD S.M.A.R.T., başlangıç ve son 7 günlük olay günlüğü derleniyor...', 'Collecting hardware, SSD S.M.A.R.T., startup & last 7-day event log...');
    if (metaEl) metaEl.textContent = tr('Hazırlanıyor...', 'Building...');
    if (copyBtn) copyBtn.disabled = true;
    if (saveBtn) saveBtn.disabled = true;
    if (saveBox) {
      saveBox.classList.add('hidden');
      saveBox.innerHTML = '';
    }
    if (!dlg.open) dlg.showModal();

    try {
      const rep = await apiGet('/api/tools/diagnostic-report');
      if (!rep || !rep.ok) throw new Error(tr('Teşhis raporu oluşturulamadı.', 'Could not generate diagnostic report.'));
      state.lastDiagMarkdown = rep.markdown || '';
      if (pre) pre.textContent = state.lastDiagMarkdown;
      if (metaEl) metaEl.textContent = `${rep.line_count || 0} ${tr('satır', 'lines')}`;
      if (copyBtn) {
        copyBtn.disabled = false;
        copyBtn.onclick = async () => {
          try {
            await copyTextSafe(state.lastDiagMarkdown);
            toast(tr('✓ Kişisel veri maskeli teşhis raporu panoya kopyalandı!', '✓ Privacy-redacted diagnostic report copied to clipboard!'), 'ok');
          } catch (err) {
            toast(err.message, 'warn');
          }
        };
      }
      if (saveBtn) {
        saveBtn.disabled = false;
        saveBtn.onclick = async () => {
          saveBtn.disabled = true;
          try {
            const r = await apiPost('/api/tools/diagnostic-report/save', { markdown: state.lastDiagMarkdown });
            if (r.ok && saveBox) {
              saveBox.innerHTML = `
                <div class="task-title"><span class="badge-pill ok">${ci('check')} ${tr('Kaydedildi', 'Saved')}</span> <span>${escHtml(r.path || '')}</span></div>
                <div><button type="button" class="btn-glass-pill sm-pill" id="diagOpenSavedFolderBtn">${ci('external')} ${tr('Rapor Klasörünü Aç', 'Open Reports Folder')}</button></div>`;
              saveBox.classList.remove('hidden');
              $('#diagOpenSavedFolderBtn')?.addEventListener('click', async () => {
                const folder = String(r.path || '').replace(/[\\/][^\\/]+$/, '');
                if (folder) {
                  await apiPost('/api/tools/open-path', { path: folder });
                }
              });
              toast(r.message || tr('✓ Rapor kaydedildi.', '✓ Report saved.'), 'ok');
            } else {
              toast(r.message || tr('Dosya kaydedilemedi.', 'Could not save file.'), 'warn');
            }
          } catch (err) {
            toast(err.message, 'warn');
          } finally {
            saveBtn.disabled = false;
          }
        };
      }
    } catch (err) {
      if (pre) pre.textContent = err.message;
      if (metaEl) metaEl.textContent = tr('Hata', 'Error');
    }
  }

  function renderStartupManagerStage(stage, rep) {
    if (!stage || !rep) return;
    const activeFilter = state.startupFilter || 'all';
    const q = (state.startupQuery || '').trim().toLowerCase();
    const allItems = rep.items || [];
    const protectedCount = allItems.filter((i) => i.protected).length;
    const filtered = allItems.filter((it) => {
      if (activeFilter === 'startup' && it.kind === 'scheduled_task') return false;
      if (activeFilter === 'tasks' && it.kind !== 'scheduled_task') return false;
      if (activeFilter === 'high' && !(it.enabled && !it.protected && it.impact === 'high')) return false;
      if (activeFilter === 'disabled' && it.enabled) return false;
      if (activeFilter === 'protected' && !it.protected) return false;
      if (q) {
        const hay = `${it.name} ${it.command} ${it.source_label} ${it.hint}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });

    const fmtBootSec = (ms) => `${(Number(ms || 0) / 1000).toFixed(1)} ${tr('sn', 's')}`;
    const boot = rep.boot_estimate || null;
    const bootBeforeMs = boot ? Number(boot.before_total_ms || 0) : 0;
    const bootAfterMs = boot ? Number(boot.after_total_ms || 0) : 0;
    const bootSavedMs = boot ? Number(boot.saved_ms || 0) : 0;
    const bootExtraMs = boot ? Number(boot.potential_extra_ms || 0) : 0;
    const afterPctWidth = bootBeforeMs > 0
      ? Math.max(12, Math.min(100, Math.round((bootAfterMs / bootBeforeMs) * 100)))
      : 100;

    const bootCompareHtml = boot ? `
      <div class="boot-compare-card" aria-label="${escHtml(tr('Açılış Süresi Karşılaştırması', 'Boot Time Comparison'))}">
        <div class="boot-compare-head">
          <div class="boot-compare-title">${ci('bolt')} <span>${tr('Tahmini Açılış Süresi (Önce → Sonra)', 'Estimated Boot Time (Before → After)')}</span></div>
          ${bootSavedMs > 0
            ? `<span class="boot-delta-pill">-${escHtml(fmtBootSec(bootSavedMs))} ${tr('daha hızlı', 'faster')} (%${boot.saved_pct || 0})</span>`
            : `<span class="boot-delta-pill idle">${tr('Henüz kazanç yok — yüksek etkili öğeleri kapatarak farkı görün', 'No savings yet — disable high-impact items below to see gains')}</span>`}
        </div>
        <div class="boot-bars-wrap">
          <div class="boot-bar-row">
            <span class="boot-bar-lbl">${tr('Önce (Tümü Açık)', 'Before (All Enabled)')}</span>
            <div class="boot-bar-track"><div class="boot-bar-fill before" style="width:100%"></div></div>
            <span class="boot-bar-val">~${escHtml(fmtBootSec(bootBeforeMs))}</span>
          </div>
          <div class="boot-bar-row">
            <span class="boot-bar-lbl">${tr('Sonra (Şu Anki Ayar)', 'After (Current Setup)')}</span>
            <div class="boot-bar-track"><div class="boot-bar-fill after" style="width:${afterPctWidth}%"></div></div>
            <span class="boot-bar-val after">~${escHtml(fmtBootSec(bootAfterMs))}</span>
          </div>
        </div>
        <div class="boot-compare-foot">
          <span>
            ${boot.bios_post_ms
              ? `${tr('Gerçek Son BIOS Zamanı:', 'Real Last BIOS Time:')} <strong>${escHtml(fmtBootSec(boot.bios_post_ms))}</strong>`
              : tr('Windows çekirdek tabanı + başlangıç yükü', 'Windows OS base + startup load')}
            ${bootExtraMs > 0
              ? ` • ${tr(`Kalan yüksek etkili öğelerle ek ~${fmtBootSec(bootExtraMs)} daha kazanılabilir`, `Up to ~${fmtBootSec(bootExtraMs)} more saveable from remaining high-impact items`)}`
              : ` • ${tr('Tüm yüksek etkili başlangıç yükleri optimize edildi!', 'All high-impact startup loads are optimized!')}`}
          </span>
          <span class="muted">${tr("BIOS süresi Windows'tan gerçek okunur; uygulama farkları tahmini açılış yüküdür.", 'BIOS time is read live from Windows; per-app deltas are estimated boot overhead.')}</span>
        </div>
      </div>` : '';

    const rowsHtml = filtered.length
      ? filtered.map((it) => {
          const impCls = it.protected ? 'ok' : (it.impact === 'high' ? 'warn' : (it.impact === 'medium' ? 'cyan' : ''));
          const statusCls = it.enabled ? 'ok' : '';
          const statusTxt = it.enabled ? tr('Etkin', 'Enabled') : tr('Devre Dışı', 'Disabled');
          const estMs = Number(it.estimated_boot_ms || 0);
          const bootPillHtml = (!it.protected && estMs > 0)
            ? (it.enabled
              ? `<span class="badge-pill" title="${escHtml(tr('Tahmini açılış yükü', 'Estimated boot overhead'))}">+${escHtml(fmtBootSec(estMs))}</span>`
              : `<span class="badge-pill ok" title="${escHtml(tr('Bu öğeyi kapatarak kazanılan tahmini süre', 'Estimated boot time saved by disabling'))}">-${escHtml(fmtBootSec(estMs))} ${tr('kazanıldı', 'saved')}</span>`)
            : '';
          const actionHtml = it.protected
            ? `<span class="badge-pill ok" title="${escHtml(tr('Sistem kararlılığı ve güvenliği için kapatma devre dışıdır.', 'Disabling is locked for system stability and security.'))}">${ci('shield-check')} ${tr('Sistem Korumalı (Kapatılamaz)', 'System Protected (Locked)')}</span>`
            : (it.enabled
              ? `<button type="button" class="btn-glass-pill sm-pill" data-startup-toggle="${escHtml(it.item_id)}" data-startup-enable="0">${tr('Devre Dışı Bırak', 'Disable')}${it.requires_admin ? ' (UAC)' : ''}</button>`
              : `<button type="button" class="btn-neon-primary sm-pill" data-startup-toggle="${escHtml(it.item_id)}" data-startup-enable="1">${ci('check')} ${tr('Etkinleştir', 'Enable')}${it.requires_admin ? ' (UAC)' : ''}</button>`);
          return `
            <div class="task-row startup-row ${it.enabled ? '' : 'is-disabled'}">
              <div class="task-copy">
                <div class="task-title">
                  <span>${escHtml(it.name)}</span>
                  <span class="badge-pill ${statusCls}">${escHtml(statusTxt)}</span>
                  <span class="badge-pill cyan">${escHtml(it.source_label)}</span>
                  <span class="badge-pill ${impCls}">${escHtml(it.impact_label)}</span>
                  ${bootPillHtml}
                </div>
                <div class="task-meta">${escHtml(it.hint)}</div>
                <div class="startup-cmd-line" title="${escHtml(it.command)}">${escHtml(it.command)}</div>
              </div>
              <div class="capsule-row-actions">
                <button type="button" class="help-q-btn" data-explain-startup="${escHtml(it.item_id)}" title="${escHtml(tr("AI'ya sor", 'Ask AI'))}" aria-label="${escHtml(it.name)}">?</button>
                ${actionHtml}
              </div>
            </div>`;
        }).join('')
      : `<div class="muted sm">${tr('Bu filtreye uyan başlangıç öğesi veya zamanlanmış görev bulunamadı.', 'No startup items or scheduled tasks match this filter.')}</div>`;

    stage.innerHTML = `
      <div class="card-head">
        <div>
          <h3 class="title-with-ico" style="margin:0;">${ci('play')} <span>${tr('Başlangıç Uygulamaları & Zamanlanmış Görevler', 'Startup Apps & Scheduled Tasks')}</span></h3>
          <div class="muted sm">${tr("Windows'un yerel StartupApproved mekanizmasını kullanır — her değişiklik otomatik BackupSnapshot alır ve 1 tıkla geri açılır.", 'Uses native Windows StartupApproved & Task Scheduler — every disable saves a 1-click reversible BackupSnapshot.')}</div>
        </div>
        <div class="hero-btn-group">
          <button type="button" class="btn-glass-pill sm-pill" id="startupOpenBackupsBtn">${ci('history')} ${tr('Yedek & Geri Al', 'Backup & Undo')}</button>
          <button type="button" class="btn-glass-pill sm-pill" id="rescanStartupBtn">${ci('refresh')} ${tr('Yeniden Tara', 'Rescan')}</button>
        </div>
      </div>

      <div class="startup-summary-grid">
        <div class="spec-tile">
          <div class="spec-k">${tr('Etkin Öğeler', 'Enabled Items')}</div>
          <div class="spec-v">${rep.enabled_count} / ${rep.total_count}</div>
        </div>
        <div class="spec-tile">
          <div class="spec-k">${tr('Yüksek Açılış Etkisi', 'High Boot Impact')}</div>
          <div class="spec-v" style="color:${rep.high_impact_count > 0 ? '#fbbf24' : '#34d399'}">${rep.high_impact_count}</div>
        </div>
        <div class="spec-tile">
          <div class="spec-k">${tr('Devre Dışı Bırakılan', 'Disabled')}</div>
          <div class="spec-v">${rep.disabled_count}</div>
        </div>
        <div class="spec-tile">
          <div class="spec-k">${tr('Üçüncü Parti Görevler', '3rd-Party Tasks')}</div>
          <div class="spec-v">${rep.task_count}</div>
        </div>
      </div>

      ${bootCompareHtml}

      <div class="startup-toolbar">
        <div class="pill-tabs mini">
          ${[
            ['all', `${tr('Tümü', 'All')} (${rep.total_count})`],
            ['startup', `${tr('Başlangıç', 'Startup')} (${rep.startup_count})`],
            ['tasks', `${tr('Görevler', 'Tasks')} (${rep.task_count})`],
            ['high', `${tr('Yüksek Etki', 'High Impact')} (${rep.high_impact_count})`],
            ['disabled', `${tr('Devre Dışı', 'Disabled')} (${rep.disabled_count})`],
            ['protected', `${tr('Sistem Korumalı', 'Protected')} (${protectedCount})`],
          ].map(([k, lbl]) => `<button type="button" class="pill-tab ${activeFilter === k ? 'active' : ''}" data-startup-filter="${k}">${escHtml(lbl)}</button>`).join('')}
        </div>
        <input type="search" class="startup-search-input" id="startupSearchInput" value="${escHtml(state.startupQuery || '')}" placeholder="${escHtml(tr('Uygulama veya görev ara...', 'Search app or task...'))}">
      </div>

      <div class="cleanup-list">${rowsHtml}</div>
    `;

    $('#rescanStartupBtn')?.addEventListener('click', () => loadActiveTool());
    $('#startupOpenBackupsBtn')?.addEventListener('click', () => switchView('backups'));
    stage.querySelectorAll('[data-startup-filter]').forEach((btn) => {
      btn.addEventListener('click', () => {
        state.startupFilter = btn.dataset.startupFilter || 'all';
        renderStartupManagerStage(stage, rep);
      });
    });
    const searchEl = $('#startupSearchInput');
    if (searchEl) {
      searchEl.addEventListener('input', () => {
        state.startupQuery = searchEl.value;
        const pos = searchEl.selectionStart;
        renderStartupManagerStage(stage, rep);
        const nextInput = $('#startupSearchInput');
        if (nextInput) {
          nextInput.focus();
          if (pos != null) nextInput.setSelectionRange(pos, pos);
        }
      });
    }
    stage.querySelectorAll('[data-explain-startup]').forEach((btn) => {
      btn.addEventListener('click', () => {
        const item = allItems.find((x) => x.item_id === btn.dataset.explainStartup);
        if (item) {
          openExplainModal({
            name: item.name,
            kind: item.kind,
            command: item.command,
            protected: Boolean(item.protected),
            hint: item.hint,
          });
        }
      });
    });
    stage.querySelectorAll('[data-startup-toggle]').forEach((btn) => {
      btn.addEventListener('click', async () => {
        const itemId = btn.dataset.startupToggle;
        const enable = btn.dataset.startupEnable === '1';
        btn.disabled = true;
        btn.textContent = tr('Uygulanıyor...', 'Applying...');
        try {
          const r = await apiPost('/api/tools/startup/toggle', { item_id: itemId, enable });
          if (r.backups) {
            state.backups = r.backups;
            renderBackups();
          }
          if (r.report) {
            state.startupReport = r.report;
            renderStartupManagerStage(stage, r.report);
          } else {
            loadActiveTool();
          }
          toast(r.message || (r.ok ? tr('Güncellendi.', 'Updated.') : tr('İşlem başarısız.', 'Action failed.')), r.ok ? 'ok' : 'warn');
        } catch (err) {
          toast(err.message, 'warn');
          renderStartupManagerStage(stage, rep);
        }
      });
    });
  }

  async function loadCleanupStorageRadar(force = false) {
    const stage = $('#cleanupStorageStage');
    if (!stage) return;
    if (!force && state.storageRadar) {
      renderStorageRadarStage(stage, state.storageRadar);
      return;
    }
    state.storageLoadSeq = (state.storageLoadSeq || 0) + 1;
    const seq = state.storageLoadSeq;
    const scanCtrl = renderToolScanningState(stage, 'storage', 2400);
    try {
      const startPath = state.treemapPath || 'C:\\';
      const rep = await apiGet(`/api/tools/storage-radar?path=${encodeURIComponent(startPath)}`);
      if (!(await scanCtrl.finish()) || state.storageLoadSeq !== seq) return;
      state.storageRadar = rep;
      renderStorageRadarStage(stage, rep);
    } catch (err) {
      scanCtrl?.cancel();
      if (state.storageLoadSeq === seq) {
        stage.innerHTML = `<div class="muted">${escHtml(err.message)}</div>`;
      }
    }
  }

  async function loadCleanupDevDisks(force = false) {
    const list = $('#cleanupDevDisksList');
    if (!list) return;
    let items = !force ? (state.devDisks || state.scan?.dev_disk_hogs || null) : null;
    if (!items || !items.length) {
      list.innerHTML = `<div class="muted sm">${tr('Geliştirici & AI disk alanları ölçülüyor...', 'Measuring Developer & AI disk footprints...')}</div>`;
      try {
        const data = await apiGet('/api/tools/bloatware');
        items = data.dev_disks || [];
        state.devDisks = items;
      } catch (err) {
        list.innerHTML = `<div class="muted">${escHtml(err.message)}</div>`;
        return;
      }
    }
    if (!items.length) {
      list.innerHTML = `<div class="muted sm">${tr('Geliştirici veya yerel AI önbellek klasörü tespit edilmedi.', 'No developer or local AI cache folders detected.')}</div>`;
      return;
    }
    list.innerHTML = items.map((d) => `
      <div class="task-row">
        <div class="task-copy">
          <div class="task-title">${escHtml(d.name)} <span class="badge-pill ${d.exists || d.installed ? 'cyan' : ''}">${escHtml(d.size_human)}</span></div>
          <div class="task-meta" title="${escHtml(d.path)}">${escHtml(d.path)} — ${escHtml(d.hint)}</div>
        </div>
        ${(d.exists || d.installed) && d.path ? `<button type="button" class="btn-glass-pill sm-pill" data-open-explorer="${escHtml(d.path)}">${ci('external')} ${tr('Klasörü Aç', 'Open Folder')}</button>` : ''}
      </div>`).join('');
    list.querySelectorAll('[data-open-explorer]').forEach((btn) => {
      btn.addEventListener('click', async () => {
        const target = btn.dataset.openExplorer;
        if (!target) return;
        try {
          const r = await apiPost('/api/tools/open-path', { path: target });
          if (r.ok) toast(tr(`Klasör açıldı: ${target}`, `Opened folder: ${target}`), 'ok');
          else toast(r.message || tr('Klasör açılamadı.', 'Could not open folder.'), 'warn');
        } catch (err) {
          toast(err.message, 'warn');
        }
      });
    });
  }

  function openCleanupTab(t, forceRefresh = false) {
    state.activeCleanTab = t;
    $$('[data-clean-tab]').forEach((x) => {
      const sel = x.dataset.cleanTab === t;
      x.classList.toggle('active', sel);
      x.setAttribute('aria-selected', sel ? 'true' : 'false');
      if (sel) x.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    });
    const panels = {
      cookies: $('#cleanupCookiesPanel'),
      storage: $('#cleanupStoragePanel'),
      duplicates: $('#cleanupDuplicatesPanel'),
      downloads: $('#cleanupDownloadsPanel'),
      devdisks: $('#cleanupDevDisksPanel'),
    };
    for (const [key, el] of Object.entries(panels)) {
      if (!el) continue;
      el.hidden = key !== t;
    }
    if (t === 'downloads') refreshDownloadsLifecycle(false);
    else if (t === 'storage') loadCleanupStorageRadar(forceRefresh);
    else if (t === 'devdisks') loadCleanupDevDisks(forceRefresh);
  }

  function renderStorageRadarStage(stage, rep) {
    if (!stage || !rep) return;
    const disks = Array.isArray(rep.physical_disks) ? rep.physical_disks : [];
    const drives = Array.isArray(rep.drives) ? rep.drives : [];
    const writers = Array.isArray(rep.top_writers) ? rep.top_writers : [];
    const heavy = Array.isArray(rep.heavy_items) ? rep.heavy_items : [];
    const tree = rep.treemap || { nodes: [], breadcrumbs: [] };

    const disksHtml = disks.length
      ? disks.map((d) => {
          const bCls = d.severity === 'critical' ? 'danger' : (d.severity === 'warn' ? 'warn' : 'ok');
          const metrics = [];
          if (d.remaining_life_pct != null) metrics.push(`${tr('Kalan Ömür', 'Life')}: %${d.remaining_life_pct}`);
          if (d.temperature_c != null) metrics.push(`${d.temperature_c} °C`);
          if (d.power_on_hours != null) metrics.push(`${d.power_on_hours} ${tr('saat', 'hrs')}`);
          if (d.read_errors != null || d.write_errors != null) {
            metrics.push(`${tr('Hata', 'Errors')}: ${(d.read_errors || 0) + (d.write_errors || 0)}`);
          }
          return `
            <div class="spec-tile storage-disk-card">
              <div class="spec-k">
                <span>${escHtml(d.bus_type)} • ${escHtml(d.media_type)} • ${escHtml(d.size_human)}</span>
                <span class="badge-pill ${bCls}">${escHtml(d.health_status)}</span>
              </div>
              <div class="spec-v">${escHtml(d.name)}</div>
              ${metrics.length ? `<div class="storage-smart-chips">${metrics.map((m) => `<span class="badge-pill cyan">${escHtml(m)}</span>`).join('')}</div>` : ''}
              <div class="task-meta">${escHtml(d.smart_note)}</div>
            </div>`;
        }).join('')
      : `<div class="spec-tile"><div class="spec-k">S.M.A.R.T.</div><div class="task-meta">${tr('Fiziksel disk bilgisi okunamadı.', 'Could not read physical disk details.')}</div></div>`;

    const drivesHtml = drives.map((drv) => {
      const pct = Math.round(drv.used_pct || 0);
      const sev = pct >= 88 ? 'warn' : 'ok';
      return `
        <div class="spec-tile storage-part-card">
          <div class="spec-k">
            <span>${escHtml(drv.letter)} ${drv.is_system ? `(${tr('Sistem', 'System')})` : ''}</span>
            <span class="badge-pill ${sev}">%${pct} ${tr('dolu', 'used')}</span>
          </div>
          <div class="spec-v">${drv.free_gb.toFixed(1)} GB ${tr('boş', 'free')} <span class="muted sm">/ ${drv.total_gb.toFixed(0)} GB</span></div>
          <div class="neon-bar-track"><div class="neon-bar-fill" style="width:${Math.min(100, pct)}%"></div></div>
          <div class="stutter-tile-act">
            <button type="button" class="btn-glass-pill sm-pill" data-treemap-go="${escHtml(drv.mountpoint)}">${ci('radar')} ${tr('Haritada Aç', 'Open Treemap')}</button>
          </div>
        </div>`;
    }).join('');

    const crumbsHtml = (tree.breadcrumbs || [])
      .map((c, idx) => `${idx > 0 ? '<span class="treemap-sep">›</span>' : ''}<button type="button" class="treemap-crumb" data-treemap-go="${escHtml(c.path)}">${escHtml(c.label)}</button>`)
      .join('');

    const nodes = Array.isArray(tree.nodes) ? tree.nodes : [];
    const treemapHtml = nodes.length
      ? nodes.map((n, idx) => {
          const weight = Math.max(10, Math.min(100, Math.round(n.pct * 2.2)));
          const tier = idx === 0 ? 'tier-1' : (idx <= 2 ? 'tier-2' : (idx <= 6 ? 'tier-3' : 'tier-4'));
          const clickAttr = n.is_dir ? `data-treemap-go="${escHtml(n.path)}"` : `data-open-explorer="${escHtml(tree.root_path)}"`;
          return `
            <button type="button" class="treemap-tile ${tier}" style="flex-grow:${weight};" ${clickAttr}>
              <div class="treemap-tile-top">
                <span class="treemap-tile-name">${n.is_dir ? '📁' : '📄'} ${escHtml(n.name)}</span>
                <span class="treemap-tile-pct">%${Number(n.pct).toFixed(1)}</span>
              </div>
              <div class="treemap-tile-size">${escHtml(n.size_human)}${n.truncated ? '+' : ''}</div>
            </button>`;
        }).join('')
      : `<div class="muted sm">${tr('Bu klasörde büyük alt öğe bulunamadı.', 'No large items found in this folder.')}</div>`;

    const heavyHtml = heavy.length
      ? heavy.map((it) => {
          const hasAction = Boolean(it.action_kind && it.action_label);
          const isUndoBtn = it.action_kind === 'enable_hibernate';
          const btnCls = isUndoBtn
            ? 'btn-glass-pill violet sm-pill'
            : (it.reclaimable ? 'btn-neon-primary sm-pill' : 'btn-glass-pill sm-pill');
          const btnIco = isUndoBtn ? ci('history') : ci('bolt');
          return `
          <div class="task-row">
            <div class="task-copy">
              <div class="task-title">
                <span>${escHtml(it.name)}</span>
                <span class="badge-pill ${it.reclaimable ? 'warn' : 'ok'}">${escHtml(it.size_human)}</span>
                <span class="badge-pill cyan">${escHtml(it.status_badge)}</span>
              </div>
              <div class="task-meta">${escHtml(it.path)} — ${escHtml(it.hint)}</div>
              ${it.undo_note ? `<div class="drv-official-hint">${ci('history')} ${escHtml(it.undo_note)}</div>` : ''}
            </div>
            <div class="capsule-row-actions">
              <button type="button" class="help-q-btn" data-explain-heavy="${escHtml(it.item_id)}" title="${escHtml(tr("AI'ya sor", 'Ask AI'))}" aria-label="${escHtml(it.name)}">?</button>
              ${hasAction ? `<button type="button" class="${btnCls}" data-storage-action="${escHtml(it.item_id)}">${btnIco} ${escHtml(it.action_label)}</button>` : ''}
              <button type="button" class="btn-glass-pill sm-pill" data-open-explorer="${escHtml(it.path)}">${ci('external')} ${tr('Klasörü Aç', 'Open Folder')}</button>
            </div>
          </div>`;
        }).join('')
      : `<div class="muted sm">${tr('Büyük ölü alan veya eski sürücü kalıntısı tespit edilmedi.', 'No large leftover bloat or superseded GPU drivers detected.')}</div>`;

    const maxWrite = Math.max(1, ...writers.map((w) => w.written_bytes || 0));
    const writersHtml = writers.length
      ? writers.map((w) => {
          const pct = Math.max(6, Math.round((w.written_bytes / maxWrite) * 100));
          return `
            <div class="storage-writer-row">
              <div class="storage-writer-head">
                <strong>${escHtml(w.name)}</strong>
                <span class="muted sm">${tr('Yazılan', 'Written')}: <strong>${escHtml(w.written_human)}</strong> • ${tr('Okunan', 'Read')}: ${escHtml(w.read_human)} (${w.proc_count} ${tr('süreç', 'proc')})</span>
              </div>
              <div class="neon-bar-track"><div class="neon-bar-fill" style="width:${pct}%"></div></div>
            </div>`;
        }).join('')
      : `<div class="muted sm">${tr('Bu oturumda yoğun disk yazımı tespit edilmedi.', 'No heavy disk writers detected in this session.')}</div>`;

    stage.innerHTML = `
      <div class="card-head">
        <h3 class="title-with-ico">${ci('disk')} <span>${tr('SSD S.M.A.R.T. Sağlık & Görsel Disk Haritası (Treemap)', 'SSD S.M.A.R.T. Health & Visual Disk Treemap')}</span></h3>
        <div class="hero-btn-group">
          <span class="badge-pill ${rep.reclaimable_bytes > 0 ? 'warn' : 'ok'}">${tr('Geri Kazanılabilir:', 'Reclaimable:')} ${escHtml(rep.reclaimable_human)}</span>
          <button type="button" class="btn-glass-pill sm-pill" id="rescanStorageBtn">${ci('refresh')} ${tr('Yeniden Tara', 'Rescan')}</button>
        </div>
      </div>

      <div class="specs-grid storage-top-grid">
        ${disksHtml}
        ${drivesHtml}
      </div>

      <section class="storage-block" aria-label="${escHtml(tr('Görsel Disk Haritası', 'Visual Disk Treemap'))}">
        <div class="card-head" style="margin-bottom:8px;">
          <div class="treemap-crumbs">
            ${tree.parent_path ? `<button type="button" class="btn-glass-pill sm-pill" data-treemap-go="${escHtml(tree.parent_path)}">↑ ${tr('Üst Klasör', 'Up')}</button>` : ''}
            <div class="treemap-crumb-trail">${crumbsHtml}</div>
          </div>
          <div class="hero-btn-group">
            <span class="muted sm">${escHtml(tree.total_scanned_human)} • ${tree.scanned_ms || 0} ms</span>
            <button type="button" class="btn-glass-pill sm-pill" data-open-explorer="${escHtml(tree.root_path)}">${ci('external')} ${tr("Explorer'da Aç", 'Open in Explorer')}</button>
          </div>
        </div>
        <div class="treemap-grid" id="treemapGrid">${treemapHtml}</div>
        <div class="muted sm" style="margin-top:6px;">${tr('İpucu: İçini görmek için herhangi bir klasör kutusuna tıklayın (sıfır arka plan CPU/GPU yükü — yalnızca tıkladığınızda tarar).', 'Tip: Click any folder tile to drill down (zero idle CPU/GPU — scans strictly on demand).')}</div>
      </section>

      <section class="storage-block">
        <div class="card-head" style="margin-bottom:8px;">
          <h3 class="sub-h3" style="margin:0;">${ci('bolt')} ${tr('Çok-GB Ölü Alan & Eski Sürücü Kalıntı Avcısı', 'Multi-GB Bloat & Superseded Driver Hunter')}</h3>
          <div class="hero-btn-group">
            <button type="button" class="btn-glass-pill sm-pill" id="storageOpenRecycleBtn">${ci('history')} ${tr('Geri Dönüşüm / Yedekler', 'Recycle Bin / Undo')}</button>
            <button type="button" class="btn-glass-pill sm-pill" id="storageJumpCookiesBtn">${ci('broom')} ${tr('Önbellek Temizliği', 'Cache Cleanup')}</button>
          </div>
        </div>
        <div class="cleanup-list">${heavyHtml}</div>
      </section>

      <section class="storage-block">
        <h3 class="sub-h3" style="margin:0 0 8px;">${ci('cpu')} ${tr("SSD'ye En Çok Veri Yazan Süreçler (Bu Oturum)", 'Top SSD Disk-Writing Processes (This Session)')}</h3>
        <div class="storage-writers-list">${writersHtml}</div>
      </section>
    `;

    $('#rescanStorageBtn')?.addEventListener('click', () => loadCleanupStorageRadar(true));
    $('#storageJumpCookiesBtn')?.addEventListener('click', () => openCleanupTab('cookies', false));
    stage.querySelectorAll('[data-treemap-go]').forEach((btn) => {
      btn.addEventListener('click', async () => {
        const nextPath = btn.dataset.treemapGo;
        if (!nextPath) return;
        state.treemapPath = nextPath;
        const gridEl = $('#treemapGrid');
        if (gridEl) {
          gridEl.innerHTML = `<div class="muted sm">${tr(`'${nextPath}' taranıyor...`, `Scanning '${nextPath}'...`)}</div>`;
        }
        try {
          const nextTree = await apiGet(`/api/tools/treemap?path=${encodeURIComponent(nextPath)}`);
          rep.treemap = nextTree;
          renderStorageRadarStage(stage, rep);
        } catch (err) {
          toast(err.message, 'warn');
        }
      });
    });
    stage.querySelectorAll('[data-open-explorer]').forEach((btn) => {
      btn.addEventListener('click', async () => {
        const target = btn.dataset.openExplorer;
        if (!target) return;
        try {
          const r = await apiPost('/api/tools/open-path', { path: target });
          if (r.ok) toast(tr(`Klasör açıldı: ${target}`, `Opened folder: ${target}`), 'ok');
          else toast(r.message || tr('Klasör açılamadı.', 'Could not open folder.'), 'warn');
        } catch (err) {
          toast(err.message, 'warn');
        }
      });
    });
    $('#storageOpenRecycleBtn')?.addEventListener('click', () => switchView('backups'));
    stage.querySelectorAll('[data-explain-heavy]').forEach((btn) => {
      btn.addEventListener('click', () => {
        const item = heavy.find((x) => x.item_id === btn.dataset.explainHeavy);
        if (item) {
          openExplainModal({
            topic: item.item_id,
            name: item.name,
            kind: 'storage',
            command: item.path,
            hint: item.hint,
          });
        }
      });
    });
    stage.querySelectorAll('[data-storage-action]').forEach((btn) => {
      btn.addEventListener('click', () => {
        const itemId = btn.dataset.storageAction;
        const item = heavy.find((x) => x.item_id === itemId);
        if (item) openStorageActionModal(item, stage);
      });
    });
  }

  function openStorageActionModal(item, stage) {
    const dlg = $('#aiModal');
    const stream = $('#aiModalStream');
    const approveBtn = $('#aiModalApproveBtn');
    const cancelBtn = $('#aiModalCancelBtn');
    const promptEl = $('#aiModalPrompt');
    const titleEl = $('#aiModalTitle');
    const subEl = $('#aiModalSub');
    const scoreEl = $('#aiModalScore');
    if (!dlg || !stream) return;

    const isRestore = item.action_kind === 'enable_hibernate';
    if (titleEl) {
      titleEl.textContent = isRestore
        ? tr('Core Optimizer • Güvenli Geri Alma', 'Core Optimizer • Safe Restore')
        : tr('Core Optimizer • Güvenli Çok-GB Temizleme', 'Core Optimizer • Safe Multi-GB Cleanup');
    }
    if (subEl) subEl.textContent = `${item.category} • ${item.path} • %100 Geri Alınabilir`;
    if (scoreEl) scoreEl.textContent = item.size_human || 'SSD';

    stream.innerHTML = '';
    approveBtn.disabled = false;
    approveBtn.innerHTML = `${isRestore ? ci('history') : ci('bolt')} ${escHtml(item.action_label)}`;
    cancelBtn.textContent = tr('İptal', 'Cancel');
    promptEl.textContent = isRestore
      ? tr('Bu ayarı eski hâline döndürmeyi onaylıyor musunuz?', 'Do you approve restoring this setting?')
      : tr('Kalıcı silme yapılmaz — geri alınabilir biçimde uygulamayı onaylıyor musunuz?', 'No permanent deletion — approve reversible execution?');

    const addBubble = (sender, text, isUser = false) => {
      const b = document.createElement('div');
      b.className = `chat-bubble ${isUser ? 'user' : ''}`;
      b.style.maxWidth = '100%';
      b.innerHTML = `<div class="chat-sender">${isUser ? '' : `${ci('sparkle')} `}${escHtml(sender)}</div><div class="chat-text"></div>`;
      stream.appendChild(b);
      const tEl = b.querySelector('.chat-text');
      tEl.textContent = text;
      stream.scrollTop = stream.scrollHeight;
      return tEl;
    };

    const summaryTxt = tr(
      `Seçilen Öğe: ${item.name}\nTahmini Alan: ${item.size_human}\nKonum: ${item.path}\n\nℹ Açıklama:\n${item.hint}\n\n↺ Geri Alma Garantisi:\n${item.undo_note}`,
      `Selected Item: ${item.name}\nEstimated Space: ${item.size_human}\nPath: ${item.path}\n\nℹ Details:\n${item.hint}\n\n↺ Undo Guarantee:\n${item.undo_note}`
    );
    dlg.showModal();
    addBubble('Core Optimizer AI', summaryTxt, false);

    approveBtn.onclick = async () => {
      approveBtn.disabled = true;
      approveBtn.innerHTML = `${ci('refresh')} ${tr('İşleniyor...', 'Running...')}`;
      addBubble(tr('Sen', 'You'), `${item.action_label} (${item.name})`, true);
      const logEl = addBubble('Core Optimizer AI', tr('Güvenli işlem başlatıldı...', 'Running safe operation...'), false);

      try {
        const r = await apiPost('/api/tools/storage-action', { item_id: item.item_id });
        if (r.backups) {
          state.backups = r.backups;
          renderBackups();
        }
        logEl.textContent = `${r.ok ? '✓' : '⚠'} ${r.message || ''}`;
        toast(r.message || (r.ok ? tr('Tamamlandı.', 'Completed.') : tr('Başarısız.', 'Failed.')), r.ok ? 'ok' : 'warn');

        if (r.ok) {
          // Silently refresh Storage Radar data in background without full 3s animation
          try {
            const refreshed = await apiGet(`/api/tools/storage-radar?path=${encodeURIComponent(state.treemapPath || 'C:\\')}`);
            state.storageRadar = refreshed;
            renderStorageRadarStage(stage, refreshed);
          } catch (_) {}
        }

        approveBtn.disabled = false;
        if (r.ok && r.undo_kind === 'enable_hibernate') {
          approveBtn.innerHTML = `${ci('history')} ${tr('Hemen Geri Aç (Undo)', 'Undo (Re-Enable)')}`;
          approveBtn.onclick = async () => {
            approveBtn.disabled = true;
            const u = await apiPost('/api/tools/storage-action', { item_id: 'heavy_hiberfil_off' });
            if (u.backups) { state.backups = u.backups; renderBackups(); }
            addBubble('Core Optimizer AI', `${u.ok ? '✓' : '⚠'} ${u.message}`, false);
            toast(u.message, u.ok ? 'ok' : 'warn');
            try {
              const refreshed = await apiGet(`/api/tools/storage-radar?path=${encodeURIComponent(state.treemapPath || 'C:\\')}`);
              state.storageRadar = refreshed;
              renderStorageRadarStage(stage, refreshed);
            } catch (_) {}
            approveBtn.disabled = false;
            approveBtn.innerHTML = `${ci('check')} ${tr('Kapat', 'Close')}`;
            approveBtn.onclick = () => dlg.close();
          };
        } else if (r.ok && r.undo_kind === 'open_recycle') {
          approveBtn.innerHTML = `${ci('history')} ${tr('Geri Dönüşüm Kutusunu Aç', 'Open Recycle Bin')}`;
          approveBtn.onclick = () => {
            apiPost('/api/backups/open-recycle', {}).catch(() => {});
            dlg.close();
          };
        } else {
          approveBtn.innerHTML = `${ci('check')} ${tr('Kapat', 'Close')}`;
          approveBtn.onclick = () => dlg.close();
        }
      } catch (err) {
        logEl.textContent = `⚠ ${err.message}`;
        approveBtn.disabled = false;
        approveBtn.innerHTML = `${ci('check')} ${tr('Kapat', 'Close')}`;
        approveBtn.onclick = () => dlg.close();
      }
    };
  }

  // (Removed simulated PWM fan curve canvas — Thermal Monitor displays real telemetry & Windows SYSCOOLPOL)

  // ==================== NATIVE <dialog> AI STREAMING SOLUTION MODAL ====================
  async function openAiSolutionModal(recIds) {
    const dlg = $('#aiModal');
    const stream = $('#aiModalStream');
    const approveBtn = $('#aiModalApproveBtn');
    const cancelBtn = $('#aiModalCancelBtn');
    const promptEl = $('#aiModalPrompt');
    const titleEl = $('#aiModalTitle');
    const subEl = $('#aiModalSub');

    if (titleEl) titleEl.textContent = tr('Core Optimizer AI • Akıllı Çözüm Modeli', 'Core Optimizer AI • Smart Fix Engine');
    if (subEl) subEl.textContent = tr('Canlı teşhis • Adım adım plan • %100 Geri Alınabilir', 'Live diagnostics • Step-by-step plan • 100% Reversible');

    stream.innerHTML = '';
    approveBtn.disabled = false;
    approveBtn.innerHTML = `${ci('sparkle')} ${tr('Onayla ve Otomatik Uygula', 'Approve & Auto-Apply')}`;
    cancelBtn.textContent = tr('İptal', 'Cancel');
    promptEl.textContent = tr('Bu otomatik çözüm planını onaylıyor musunuz?', 'Do you approve this automated fix plan?');

    const curScore = getEffectiveHealthScore(null);
    $('#aiModalScore').textContent = curScore != null ? tr(`%${curScore} SAĞLIK`, `${curScore}% HEALTH`) : 'AI';

    const addModalBubble = (sender, text, isUser = false, typewriter = false) => {
      const b = document.createElement('div');
      b.className = `chat-bubble ${isUser ? 'user' : ''}`;
      b.style.maxWidth = '100%';
      b.innerHTML = `<div class="chat-sender">${isUser ? '' : `${ci('sparkle')} `}${escHtml(stripLeadingIcon(sender))}</div><div class="chat-text"></div>`;
      stream.appendChild(b);
      const tEl = b.querySelector('.chat-text');
      if (!typewriter || state.motionPaused) {
        tEl.textContent = text;
        stream.scrollTop = stream.scrollHeight;
      } else {
        let i = 0;
        const tick = () => {
          if (!dlg.open) return;
          i = Math.min(text.length, i + 14);
          tEl.textContent = text.slice(0, i);
          stream.scrollTop = stream.scrollHeight;
          if (i < text.length) setTimeout(tick, 14);
        };
        tick();
      }
      return tEl;
    };

    dlg.showModal();
    const loadingEl = addModalBubble('Core Optimizer AI', tr('Canlı sistem telemetrisi ve sağlık bulguları analiz ediliyor...', 'Analyzing live telemetry and health findings...'));

    let planData;
    try {
      planData = await apiPost('/api/findings/plan', { rec_ids: recIds });
    } catch (err) {
      loadingEl.textContent = `Error: ${err.message}`;
      return;
    }

    const plans = planData.plans || [];
    const sc = getEffectiveHealthScore(planData.health_score);
    $('#aiModalScore').textContent = sc != null ? tr(`%${sc} SAĞLIK`, `${sc}% HEALTH`) : 'AI';

    let intro = '';
    if (!planData.has_scan) {
      intro = tr(
        'Canlı sistem taraması henüz bitmedi. Onaylarsan taramayı şimdi başlatıp sonuçlar hazır olduğunda sana özel otomatik çözüm planını çıkarayım.',
        'A live scan has not completed yet. Approve to start a full health scan right now.'
      );
    } else if (!plans.length) {
      const isCleanScore = sc == null || sc >= 80;
      intro = isCleanScore
        ? tr(
            `Harika haber! Sistemin %${sc} sağlık skoruyla gayet temiz. İstersen senin için koruyucu bir C: önbellek ve RAM rahatlatması uygulayabilirim. Onaylıyor musun?`,
            `Great news! Your system is healthy at ${sc}%. Would you like me to run a light preventive C: temp & RAM refresh?`
          )
        : tr(
            `Sistem sağlık skorun şu an %${sc} seviyesinde. İstersen senin için hızlı bir C: önbellek temizliği ve RAM tazelemesi uygulayarak sistemi rahatlatabilirim. Onaylıyor musun?`,
            `Your system health is currently at ${sc}%. Would you like me to run a quick C: cache & RAM refresh to boost responsiveness?`
          );
    } else if (plans.length === 1) {
      const p = plans[0];
      intro = tr(
        `Merhaba! '${p.finding_title}' bulgusunu inceledim. Hiçbir ayarı elle aramana gerek yok — senin yerine otomatik olarak şunları yapacağım:\n\n${p.steps.map((s, i) => `  ${i + 1}. ${s}`).join('\n')}\n\n${p.safety_note}\n\nBu işlemi şimdi otomatik uygulamamı onaylıyor musun?`,
        `Hello! I inspected '${p.finding_title}'. I can resolve it automatically for you:\n\n${p.steps.map((s, i) => `  ${i + 1}. ${s}`).join('\n')}\n\n${p.safety_note}\n\nDo you approve me to run this now?`
      );
    } else {
      intro = tr(
        `Merhaba! Sistem Sağlık Raporunu (%${sc} Sağlık) analiz ettim ve skorunu düşüren ${plans.length} temel iyileştirme tespit ettim. Hepsini senin yerine otomatik, güvenli ve %100 geri alınabilir biçimde çözebilirim:\n\n${plans.map((p, i) => `  ${i + 1}. ${p.action_title}`).join('\n')}\n\nAşağıdan istediğin adımları seçili bırakabilirsin. Onaylıyor musun?`,
        `Hello! I analyzed your System Health Report (${sc}% Health) and found ${plans.length} improvements lowering your score. I can fix all of them automatically and 100% reversibly:\n\n${plans.map((p, i) => `  ${i + 1}. ${p.action_title}`).join('\n')}\n\nReview the checklist below. Do you approve?`
      );
    }

    loadingEl.parentElement.remove();
    addModalBubble('Core Optimizer AI', intro, false, true);

    if (plans.length > 1) {
      const listDiv = document.createElement('div');
      listDiv.className = 'task-list';
      listDiv.style.maxHeight = '210px';
      listDiv.innerHTML = plans
        .map((p, idx) => `
          <label class="task-row">
            <input type="checkbox" class="neon-check modal-plan-chk" value="${escHtml(p.rec_id)}" checked>
            <div class="task-copy">
              <div class="task-title">${idx + 1}. ${escHtml(p.action_title)}</div>
              <div class="task-meta">${escHtml((p.steps || []).slice(0, 2).join(' • '))}</div>
              <div class="muted sm" style="color:#86efac;">${escHtml(p.safety_note)}</div>
            </div>
          </label>`)
        .join('');
      stream.appendChild(listDiv);
    }

    approveBtn.onclick = async () => {
      if (!planData.has_scan) {
        dlg.close();
        startRealScan();
        return;
      }
      const chosenIds = plans.length > 1
        ? Array.from(stream.querySelectorAll('.modal-plan-chk:checked')).map((c) => c.value)
        : (plans.length === 1 ? [plans[0].rec_id] : ['find_ram_high']);

      if (!chosenIds.length) {
        toast(tr('En az bir adım seçmelisiniz.', 'Select at least one step.'), 'warn');
        return;
      }

      approveBtn.disabled = true;
      approveBtn.innerHTML = `${ci('refresh')} ${tr('Uygulanıyor...', 'Applying...')}`;
      addModalBubble(tr('Sen', 'You'), tr(`Onaylıyorum — ${chosenIds.length} çözümü otomatik uygula!`, `Approved — apply ${chosenIds.length} fix(es) automatically!`), true);
      const logEl = addModalBubble('Core Optimizer AI', tr('Otomatik çözüm motoru başlatıldı...', 'Auto-fix engine started...'));

      const lines = [];
      let okCount = 0;
      for (let i = 0; i < chosenIds.length; i++) {
        const rid = chosenIds[i];
        const planMeta = plans.find((p) => p.rec_id === rid);
        lines.push(`[${i + 1}/${chosenIds.length}] ${planMeta ? planMeta.action_title : rid}...`);
        logEl.textContent = lines.join('\n');
        stream.scrollTop = stream.scrollHeight;
        try {
          const r = await apiPost('/api/findings/execute', { rec_id: rid });
          if (r.ok) okCount++;
          lines.push(`   ${r.message}`);
          if (r.scan) {
            state.scan = r.scan;
            syncOpenModalsHealth();
          }
          if (r.backups) state.backups = r.backups;
        } catch (err) {
          lines.push(`   ${err.message}`);
        }
        logEl.textContent = lines.join('\n');
        stream.scrollTop = stream.scrollHeight;
      }

      addModalBubble(
        'Core Optimizer AI',
        tr(
          `Tüm onaylanan işlemler tamamlandı! (${okCount}/${chosenIds.length} başarılı). Her değişiklik Yedek & Geri Al kasasına kaydedildi — sağlık skorun güncellendi.`,
          `All approved fixes complete! (${okCount}/${chosenIds.length} succeeded). Every change is saved in Backup & Revert — health score updated.`
        ),
        false,
        true
      );
      promptEl.textContent = tr(`Tamamlandı (${okCount}/${chosenIds.length}) — %100 Geri Alınabilir`, `Complete (${okCount}/${chosenIds.length}) — 100% Reversible`);
      approveBtn.disabled = false;
      approveBtn.innerHTML = `${ci('check')} ${tr('Tamamlandı — Kapat', 'Done — Close')}`;
      approveBtn.onclick = () => dlg.close();
      await refreshScanData();
      renderAll();
      syncOpenModalsHealth();
    };
  }

  // Fallback for light-dismiss (<dialog closedby="any">) per modern-web-guidance
  function installDialogGuards() {
    for (const dlg of $$('dialog.cosmic-dialog')) {
      if (dlg.id === 'exitConfirmModal') continue;
      dlg.addEventListener('close', () => { dlg.returnValue = ''; });
    }
    if (!('closedBy' in HTMLDialogElement.prototype)) {
      const outside = (e, d) => {
        const r = d.getBoundingClientRect();
        return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
      };
      for (const dlg of $$('dialog[closedby="any"]')) {
        let downOut = false;
        dlg.addEventListener('pointerdown', (e) => { downOut = outside(e, dlg); });
        dlg.addEventListener('pointerup', (e) => { if (downOut && outside(e, dlg)) dlg.close(); });
      }
    }
  }

  // ==================== TODAY'S MAINTENANCE GOALS MODAL ====================
  function loadDailyCompletedGoals() {
    try {
      const key = `coreoptimizer_goals_${new Date().toISOString().slice(0, 10)}`;
      const arr = JSON.parse(localStorage.getItem(key) || '[]');
      if (Array.isArray(arr)) state.completedGoals = new Set(arr);
    } catch (_) {}
  }

  function saveDailyCompletedGoals() {
    try {
      const key = `coreoptimizer_goals_${new Date().toISOString().slice(0, 10)}`;
      localStorage.setItem(key, JSON.stringify(Array.from(state.completedGoals)));
    } catch (_) {}
  }

  function renderFocusGoalsModal() {
    const isGoalDone = (c) => c.severity === 'clean' || c.status_level === 'ok' || state.completedGoals.has(c.cat_id);
    const list = $('#focusGoalsList');
    const cats = state.scan ? (state.scan.quick_health || []) : [];
    const total = cats.length || 5;
    const done = cats.filter((c) => isGoalDone(c)).length;

    const pendingCountModal = cats.length ? Math.max(0, total - done) : 0;
    $('#focusGoalsRatioPill').textContent = !cats.length
      ? '—'
      : (pendingCountModal === 0 ? tr('Sorun Yok', 'All Clear') : tr(`${pendingCountModal} Öneri`, `${pendingCountModal} Pending`));
    $('#focusGoalsBar').style.width = `${Math.round((done / total) * 100)}%`;

    if (!cats.length) {
      list.innerHTML = `<div class="task-row"><div class="task-copy"><div class="task-title">${tr('Canlı tarama verileri hazırlanıyor — sistem kontrolleri birazdan listelenecek...', 'Live scan data is loading — system checks will appear in a moment...')}</div></div></div>`;
      $('#runAllPendingGoalsBtn').disabled = true;
      return;
    }

    const pendingIds = cats
      .filter((c) => !isGoalDone(c))
      .map((c) => c.cat_id);
    const runAllBtn = $('#runAllPendingGoalsBtn');
    if (runAllBtn) {
      runAllBtn.disabled = pendingIds.length === 0;
      runAllBtn.innerHTML =
        pendingIds.length === 0
          ? `${ci('check')} ${tr('Sistem Güncel — Sorun Yok', 'System Healthy — All Clear')}`
          : `${ci('sparkle')} ${tr(`Önerileri Güvenle Uygula (${pendingIds.length})`, `Apply Suggestions (${pendingIds.length})`)}`;
    }

    list.innerHTML = cats
      .map((c) => {
        const isDone = isGoalDone(c);
        const badgeCls = isDone ? 'ok' : (c.severity === 'warn' || c.status_level === 'critical' ? 'warn' : 'cyan');
        const statusTxt = isDone ? tr('Sorun Yok', 'Healthy') : (c.status_text || c.metric_text || tr('Öneri', 'Suggestion'));
        const detailTxt = c.detail_text || c.summary || '';
        const actionBtn = isDone
          ? `<button type="button" class="btn-glass-pill" data-run-goal="${escHtml(c.cat_id)}">${ci('refresh')} ${tr('Tekrar Kontrol', 'Re-check')}</button>`
          : `<button type="button" class="btn-neon-primary" data-run-goal="${escHtml(c.cat_id)}">${ci('sparkle')} ${tr('Uygula', 'Apply')}</button>`;
        return `
          <div class="task-row" style="${isDone ? 'border-color:rgba(52,211,153,0.38);' : ''}">
            <div class="task-copy">
              <div class="task-title">${quickHealthIcon(c.cat_id)} <span>${escHtml(c.title)}</span> <span class="badge-pill ${badgeCls}">${isDone ? `${ci('check')} ` : ''}${escHtml(statusTxt)}</span></div>
              <div class="task-meta">${escHtml(detailTxt)}</div>
            </div>
            ${actionBtn}
          </div>`;
      })
      .join('');
  }

  function openFocusGoalsModal() {
    renderFocusGoalsModal();
    $('#focusGoalsModal').showModal();
  }

  function showGoalsCelebrationModal(latestMessage = '') {
    const dlg = $('#goalsCelebrationModal');
    const wrap = $('#goalsCelebSummary');
    if (!dlg || !wrap) return;
    const cats = state.scan ? (state.scan.quick_health || []) : [];
    const total = cats.length || 5;
    $('#goalsCelebTitle').textContent = tr('Tüm Günlük Hedefler Tamamlandı!', 'All Daily Goals Completed!');
    $('#goalsCelebSub').textContent = tr(
      `${total} / ${total} bakım hedefi başarıyla gerçekleştirildi — sistemin maksimum formda!`,
      `${total} / ${total} maintenance goals completed — your PC is in peak condition!`
    );
    $('#goalsCelebOkBtn').innerHTML = `${ci('sparkle')} ${tr('Harika, Devam Et', 'Awesome, Continue')}`;

    const rowsHtml = cats
      .map((c) => `
        <div class="task-row" style="border-color:rgba(52,211,153,0.4);">
          <div class="task-copy">
            <div class="task-title">${quickHealthIcon(c.cat_id)} <span>${escHtml(c.title)}</span></div>
          </div>
          <span class="badge-pill ok">${ci('check')} ${tr('Tamamlandı', 'Done')}</span>
        </div>`)
      .join('');

    const msgHtml = latestMessage
      ? `<div class="muted sm" style="padding:2px 4px;">${escHtml(latestMessage)}</div>`
      : '';

    const savedNote = `
      <div class="celeb-saved-note">
        <strong>${ci('disk')} ${tr('Ayarlar Kalıcı Olarak Kaydedildi:', 'Settings Saved Permanently:')}</strong>
        ${tr(
          'Yaptığın tüm düzeltmeler ve tamamlanan hedefler profiline işlendi. Uygulamayı kapatıp açtığında sıfırlanmaz; istediğin zaman Yedek & Geri Al sekmesinden geri dönebilirsin.',
          'All fixes and completed goals are saved to your profile. They stay preserved across restarts, and you can revert anytime from Backup & Undo.'
        )}
      </div>`;

    wrap.innerHTML = `${rowsHtml}${msgHtml}${savedNote}`;
    const goalsDlg = $('#focusGoalsModal');
    if (goalsDlg && goalsDlg.open) goalsDlg.close();
    if (!dlg.open) dlg.showModal();
  }

  function areAllGoalsCompleted() {
    const cats = state.scan ? (state.scan.quick_health || []) : [];
    if (!cats.length) return false;
    return cats.every((c) => c.severity === 'clean' || c.status_level === 'ok' || state.completedGoals.has(c.cat_id));
  }

  async function executeMaintenanceGoals(goalIds, triggerBtn = null) {
    if (!goalIds || !goalIds.length) return;
    const wasAllDone = areAllGoalsCompleted();
    if (triggerBtn) {
      triggerBtn.disabled = true;
      triggerBtn.textContent = tr('⟳ Uygulanıyor...', '⟳ Running...');
    }
    const fb = $('#focusGoalsFeedback');
    if (fb) fb.textContent = tr('Bakım hedefi otomatik yedek alınarak gerçekleştiriliyor...', 'Completing maintenance goal with automatic backup...');

    try {
      const r = await apiPost('/api/quick-health/run', { selected_ids: goalIds });
      if (r.backups) state.backups = r.backups;
      if (Array.isArray(r.completed_goals)) {
        state.completedGoals = new Set(r.completed_goals);
      } else {
        for (const gid of goalIds) state.completedGoals.add(gid);
      }
      if (r.scan) state.scan = r.scan;
      saveDailyCompletedGoals();

      await refreshScanData();
      renderAll();
      renderFocusGoalsModal();
      if (fb) fb.textContent = r.message || tr('✓ İyileştirme uygulandı!', '✓ Improvement applied!');
      toast(r.message || tr('✓ Seçilen sistem iyileştirmesi uygulandı.', '✓ Selected system improvement applied.'), r.ok ? 'ok' : 'warn');
    } catch (err) {
      toast(err.message, 'warn');
      renderFocusGoalsModal();
    }
  }

  // ==================== ACTIONS & POLLING ====================
  function formatBytesJS(n) {
    const units = ['B', 'KB', 'MB', 'GB', 'TB'];
    let v = Number(n || 0), u = 0;
    while (v >= 1024 && u < units.length - 1) { v /= 1024; u++; }
    return `${v.toFixed(u === 0 ? 0 : 1)} ${units[u]}`;
  }

  async function startRealScan() {
    await apiPost('/api/scan/start', {});
    state.isScanning = true;
    state.wasScanning = true;
    toast(tr('Akıllı sistem taraması başlatıldı...', 'Smart system scan started...'));
    renderHome();
  }

  async function refreshScanData() {
    const data = await apiGet('/api/scan/result');
    state.scan = data.scan;
    if (Array.isArray(data.completed_goals)) {
      state.completedGoals = new Set(data.completed_goals);
    }
    state.cleanupItems = data.cleanup_items || [];
    state.cleanupSelected = new Set(state.cleanupItems.filter((i) => i.default_selected).map((i) => i.item_id));
    state.dupSelected = new Set();
    if (state.scan) {
      for (const g of state.scan.duplicate_groups) {
        if (g.advice?.default_selected) {
          for (const c of g.copies) state.dupSelected.add(c.item_id);
        }
      }
    }
    state.backups = await apiGet('/api/backups');
  }

  function renderCapsuleDeltaCard(delta) {
    const card = $('#capsuleDeltaCard');
    if (!card) return;
    if (!delta) {
      card.classList.add('hidden');
      card.innerHTML = '';
      return;
    }
    const signInt = (n) => (n > 0 ? `+${n}` : `${n}`);
    const ramNeg = Number(delta.ram_delta_mb || 0) < -0.5;
    const diskNeg = Number(delta.disk_delta_mb || 0) < -0.5;
    const diffHtml = (delta.changed_settings || [])
      .map((it) => `<span class="delta-diff-chip">${escHtml(it.name)}: ${escHtml(it.before)} → <strong>${escHtml(it.after)}</strong></span>`)
      .join('');
    const revertedBadge = delta._reverted
      ? `<span class="badge-pill ok">${ci('check')} ${tr('Geri Alındı', 'Reverted')}</span>`
      : (delta.snapshot_id
          ? `<button type="button" class="btn-glass-pill violet" data-restore-snap="${escHtml(delta.snapshot_id)}">${ci('history')} ${tr('Tek Tıkla Geri Al', '1-Click Revert')}</button>`
          : '');
    card.innerHTML = `
      <div class="delta-head">
        <div class="delta-head-left">
          <span class="badge-pill ok">${ci('bolt')} ${tr('Etki Kanıtı (Delta)', 'Impact Proof (Delta)')}</span>
          <h3>${escHtml(delta.capsule_title || delta.capsule_id)}</h3>
          ${delta.snapshot_id ? `<span class="badge-pill cyan">${ci('shield-check')} ${escHtml(delta.snapshot_id)}</span>` : ''}
        </div>
        <div class="delta-head-actions">
          ${revertedBadge}
          <button type="button" class="btn-glass-pill sm-pill" id="closeDeltaCardBtn" aria-label="${tr('Kapat', 'Close')}">${ci('close')}</button>
        </div>
      </div>
      <div class="delta-grid-4">
        <div class="delta-tile">
          <span class="delta-tile-lbl">${tr('Serbest RAM Değişimi', 'Free RAM Change')}</span>
          <span class="delta-tile-val ${ramNeg ? 'neg' : ''}">${escHtml(delta.ram_delta_text || '0.0 MB')}</span>
          <span class="delta-tile-sub">${Number(delta.ram_before_mb || 0).toFixed(0)} MB → ${Number(delta.ram_after_mb || 0).toFixed(0)} MB</span>
        </div>
        <div class="delta-tile">
          <span class="delta-tile-lbl">${tr('Boş Disk Kazanımı', 'Free Disk Gained')}</span>
          <span class="delta-tile-val ${diskNeg ? 'neg' : ''}">${escHtml(delta.disk_delta_text || '0.0 MB')}</span>
          <span class="delta-tile-sub">${Number(delta.disk_before_gb || 0).toFixed(2)} GB → ${Number(delta.disk_after_gb || 0).toFixed(2)} GB</span>
        </div>
        <div class="delta-tile">
          <span class="delta-tile-lbl">${tr('Süreç / Servis Değişimi', 'Process / Service Delta')}</span>
          <span class="delta-tile-val">${signInt(delta.process_delta || 0)} / ${signInt(delta.service_delta || 0)}</span>
          <span class="delta-tile-sub">${tr('Süreç', 'Proc')}: ${delta.process_before}→${delta.process_after} • ${tr('Servis', 'Svc')}: ${delta.service_before}→${delta.service_after}</span>
        </div>
        <div class="delta-tile">
          <span class="delta-tile-lbl">${tr('Değişen Ayar Sayısı', 'Settings Changed')}</span>
          <span class="delta-tile-val">${Number(delta.changed_settings_count || 0)} ${tr('Ayar', 'Changed')}</span>
          <span class="delta-tile-sub">${Number(delta.already_optimal_count || 0)} ${tr('ayar zaten optimizeydi', 'already optimal')}</span>
        </div>
      </div>
      ${diffHtml ? `<div class="delta-diff-strip">${diffHtml}</div>` : ''}`;
    card.classList.remove('hidden');
    $('#closeDeltaCardBtn')?.addEventListener('click', () => {
      state.lastCapsuleDelta = null;
      renderCapsuleDeltaCard(null);
    });
  }

  async function openDryRunModal(kind, payload = {}) {
    const dlg = $('#dryRunModal');
    if (!dlg) return;
    const titleEl = $('#dryRunTitle');
    const subEl = $('#dryRunSub');
    const icoEl = $('#dryRunIcon');
    const countPill = $('#dryRunCountPill');
    const metaBar = $('#dryRunMetaBar');
    const listEl = $('#dryRunList');
    const footEl = $('#dryRunFootNote');
    const applyBtn = $('#dryRunApplyBtn');
    const cancelBtn = $('#dryRunCancelBtn');

    if (icoEl) icoEl.innerHTML = ci('eye');
    if (titleEl) titleEl.textContent = tr('Değişiklikleri Önizle (Dry-Run)', 'Preview Changes (Dry-Run)');
    if (subEl) subEl.textContent = tr('Canlı sistem ayarları salt okunur analiz ediliyor...', 'Analyzing live system settings (read-only)...');
    if (countPill) countPill.textContent = '...';
    if (metaBar) metaBar.innerHTML = '';
    if (listEl) listEl.innerHTML = `<div class="muted">${tr('Simülasyon hazırlanıyor — sistemde hiçbir değişiklik yapılmaz...', 'Running read-only simulation — no changes made...')}</div>`;
    if (cancelBtn) cancelBtn.textContent = tr('Kapat', 'Close');
    if (applyBtn) applyBtn.disabled = true;
    if (!dlg.open) dlg.showModal();

    try {
      const endpoint = kind === 'capsule' ? '/api/capsule/preview' : '/api/tools/optimizer/preview';
      const resp = await apiPost(endpoint, payload);
      const prev = resp.preview || {};
      const items = Array.isArray(prev.items) ? prev.items : [];
      if (icoEl) icoEl.innerHTML = kind === 'capsule' ? capsuleIcon(payload.capsule_id || prev.capsule_id) : ci('sliders');
      if (titleEl) {
        const baseTitle = prev.capsule_title || prev.title || tr('Dry-Run Önizleme', 'Dry-Run Preview');
        titleEl.textContent = `${baseTitle} — ${tr('Önizleme (Dry-Run)', 'Preview (Dry-Run)')}`;
      }
      if (subEl) {
        subEl.textContent = tr(
          'Salt okunur simülasyon tamamlandı • Sistemde henüz hiçbir ayar değiştirilmedi',
          'Read-only simulation complete • No system settings have been modified yet'
        );
      }
      const wc = Number(prev.will_change_count || 0);
      const ao = Number(prev.already_optimal_count || 0);
      if (countPill) {
        countPill.textContent = tr(`${wc} Değişecek • ${ao} Optimize`, `${wc} Will Change • ${ao} Optimal`);
      }
      if (metaBar) {
        metaBar.innerHTML = `
          <span class="dryrun-meta-pill">${ci('broom')} ${tr('Tahmini Önbellek:', 'Est. Cache:')} <strong>${escHtml(prev.estimated_cache_human || '0 B')}</strong> (${Number(prev.estimated_cache_files || 0).toLocaleString()} ${tr('dosya', 'files')})</span>
          <span class="dryrun-meta-pill">${ci('shield-check')} ${prev.reversible ? tr('%100 Geri Alınabilir', '100% Reversible') : tr('Kısmen Geri Alınabilir', 'Partially Reversible')}</span>`;
      }
      if (listEl) {
        listEl.innerHTML = items.length
          ? items.map((it) => `
              <div class="dryrun-row ${it.already_optimal ? 'optimal' : 'changing'}">
                <div class="dryrun-row-top">
                  <div class="dryrun-row-name">
                    <span class="dryrun-cat-tag">${escHtml(it.category || '')}</span>
                    <span>${escHtml(it.name || '')}</span>
                  </div>
                  <span class="badge-pill ${it.already_optimal ? 'ok' : 'warn'}">${it.already_optimal ? `${ci('check')} ${tr('Zaten Optimize', 'Already Optimal')}` : escHtml(it.status_label || tr('Değiştirilecek', 'Will Change'))}</span>
                </div>
                <div class="dryrun-transition">
                  <span class="dryrun-val cur">${escHtml(it.current_value || '—')}</span>
                  <span class="dryrun-arrow">→</span>
                  <span class="dryrun-val tgt">${escHtml(it.target_value || '—')}</span>
                </div>
                ${it.detail ? `<div class="task-meta">${escHtml(it.detail)}</div>` : ''}
              </div>`).join('')
          : `<div class="muted">${tr('Önizlenecek ayar bulunamadı.', 'No settings found to preview.')}</div>`;
      }
      if (footEl) footEl.textContent = prev.reversibility_summary || '';
      if (applyBtn) {
        applyBtn.disabled = false;
        applyBtn.innerHTML = wc > 0
          ? `${ci('play')} ${tr(`Onayla ve Uygula (${wc} değişiklik)`, `Confirm & Apply (${wc} changes)`)}`
          : `${ci('play')} ${tr('Yine de Uygula (Yedekli)', 'Apply Anyway (Snapshot)')}`;
        applyBtn.onclick = async () => {
          dlg.close();
          if (kind === 'capsule') {
            await runCapsuleAction(payload.capsule_id || 'gaming', {
              customApps: Array.isArray(payload.custom_apps) ? payload.custom_apps : null,
              skipCustomPicker: payload.capsule_id === 'custom' && Array.isArray(payload.custom_apps),
            });
          } else {
            const r = await apiPost('/api/tools/optimizer/apply', payload.opt_id ? { opt_id: payload.opt_id } : {});
            toast(r.message || tr('Optimizasyon uygulandı.', 'Optimization applied.'), 'ok');
            state.backups = r.backups || state.backups;
            loadActiveTool();
          }
        };
      }
    } catch (err) {
      if (listEl) listEl.innerHTML = `<div class="muted">${escHtml(err.message)}</div>`;
    }
  }

  async function runCapsuleAction(cid, opts = {}) {
    if (cid === 'custom' && !opts.skipCustomPicker) {
      openCustomAppsModal();
      return;
    }
    toast(tr('Kapsül uygulanıyor (otomatik yedek alınıyor)...', 'Applying capsule (taking automatic snapshot)...'));
    try {
      const body = { capsule_id: cid };
      if (Array.isArray(opts.customApps)) body.custom_apps = opts.customApps;
      const r = await apiPost('/api/capsule/run', body);
      state.activeCapsuleId = cid;
      state.backups = r.backups || state.backups;
      if (r.auto_capsule) state.autoCapsule = r.auto_capsule;
      if (r.delta) {
        state.lastCapsuleDelta = r.delta;
        renderCapsuleDeltaCard(r.delta);
        $('#capsuleDeltaCard')?.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
      }
      toast(r.summary, r.ok ? 'ok' : 'warn');
      renderAll();
    } catch (err) {
      toast(err.message, 'warn');
    }
  }

  async function openCustomAppsModal() {
    const dlg = $('#customAppsModal');
    const wrap = $('#customAppsList');
    const titleEl = $('#customAppsTitle');
    const subEl = dlg?.querySelector('.dialog-sub');
    const footEl = dlg?.querySelector('.dialog-footer .muted');
    const cancelBtn = dlg?.querySelector('button[value="cancel"]');
    const prevBtn = $('#previewCustomAppsBtn');
    const saveBtn = $('#saveRunCustomAppsBtn');
    if (titleEl) titleEl.textContent = tr('Özel Uygulamalar Kapsülü', 'Custom Apps Capsule');
    if (subEl) subEl.textContent = tr('Yüksek CPU önceliği verilecek uygulamaları seçin', 'Select apps to receive high CPU priority');
    if (footEl) footEl.textContent = tr('İşlem öncesi otomatik yedek alınır.', 'An automatic snapshot is taken before applying.');
    if (cancelBtn) cancelBtn.textContent = tr('İptal', 'Cancel');
    if (prevBtn) prevBtn.innerHTML = `${ci('eye')} ${tr('Önizle (Dry-Run)', 'Preview (Dry-Run)')}`;
    if (saveBtn) saveBtn.innerHTML = `${ci('play')} ${tr('Kaydet ve Uygula', 'Save & Apply')}`;
    wrap.innerHTML = `<div class="muted">${tr('Uygulamalar taranıyor...', 'Discovering apps...')}</div>`;
    dlg.showModal();
    const data = await apiGet('/api/apps/discover');
    const sel = new Set(data.selected || []);
    wrap.innerHTML = (data.apps || [])
      .map((item) => {
        const lbl = typeof item === 'string' ? item : (item.label || item.exe || '');
        const exe = typeof item === 'string' ? item : (item.exe || item.label || '');
        return `
        <label class="task-row">
          <input type="checkbox" class="neon-check custom-app-chk" value="${escHtml(exe)}" ${sel.has(exe) ? 'checked' : ''}>
          <span class="task-title">${escHtml(lbl)}</span>
        </label>`;
      })
      .join('');
    const getPicked = () => Array.from(wrap.querySelectorAll('.custom-app-chk:checked')).map((c) => c.value);
    if (prevBtn) {
      prevBtn.onclick = () => {
        const picked = getPicked();
        dlg.close();
        openDryRunModal('capsule', { capsule_id: 'custom', custom_apps: picked });
      };
    }
    $('#saveRunCustomAppsBtn').onclick = async () => {
      const picked = getPicked();
      dlg.close();
      await runCapsuleAction('custom', { customApps: picked, skipCustomPicker: true });
    };
  }

  // ==================== SMART DNS STANDALONE VIEW ====================
  async function loadSmartDnsStatus() {
    try {
      const st = await apiGet('/api/dns/status');
      state.dnsStatus = st;
      if (st && st.network_latency) {
        state.netLatencyStatus = st.network_latency;
      }
      renderSmartDns();
      renderNetworkQualityCard();
      updateHomeDnsSnippet();
    } catch (err) {
      toast(tr(`DNS bilgisi okunamadı: ${err.message}`, `Could not read DNS status: ${err.message}`), 'warn');
    }
  }

  function updateHomeDnsSnippet() {
    const el = $('#homeDnsSummary');
    const st = state.dnsStatus;
    if (!el || !st || !st.ok) return;
    const srvTxt = (st.servers && st.servers.length) ? st.servers.join(', ') : tr('Otomatik (DHCP)', 'Auto (DHCP)');
    el.textContent = tr(
      `Aktif: ${st.adapter_name} (${st.connection_type}) • DNS: ${srvTxt}. Canlı ms testiyle en hızlı DNS'i tek tıkla seç.`,
      `Active: ${st.adapter_name} (${st.connection_type}) • DNS: ${srvTxt}. Run live ms test to apply the fastest DNS.`
    );
  }

  async function runSmartDnsBenchmarkUI() {
    if (state.dnsBenchmarking) return;
    state.dnsBenchmarking = true;
    const btn = $('#dnsBenchBtn');
    const pill = $('#dnsBenchMetaPill');
    if (btn) btn.disabled = true;
    if (pill) pill.textContent = tr('Canlı UDP ms ölçülüyor...', 'Measuring live UDP ms...');
    try {
      const r = await apiPost('/api/dns/benchmark', {});
      state.dnsBenchmark = r;
      if (r.network) {
        state.dnsStatus = { ...(state.dnsStatus || {}), ...r.network, active_snapshot: r.active_snapshot };
      }
      renderSmartDns();
      updateHomeDnsSnippet();
      if (r.fastest) {
        toast(
          tr(
            `En hızlı DNS: ${r.fastest.name} (${r.fastest.avg_ms} ms)` + (r.runner_up ? ` • #2: ${r.runner_up.name} (${r.runner_up.avg_ms} ms)` : ''),
            `Fastest DNS: ${r.fastest.name} (${r.fastest.avg_ms} ms)` + (r.runner_up ? ` • #2: ${r.runner_up.name} (${r.runner_up.avg_ms} ms)` : '')
          ),
          'ok'
        );
      }
    } catch (err) {
      toast(tr(`DNS testi başarısız: ${err.message}`, `DNS benchmark failed: ${err.message}`), 'warn');
    } finally {
      state.dnsBenchmarking = false;
      if (btn) btn.disabled = false;
    }
  }

  async function applySmartDnsUI(providerId, label = '') {
    toast(tr(`${label || providerId} DNS uygulanıyor (önce Snapshot yedeği alınıyor)...`, `Applying ${label || providerId} DNS (creating Snapshot first)...`));
    try {
      const r = await apiPost('/api/dns/apply', { provider_id: providerId, label });
      if (r.status) state.dnsStatus = r.status;
      if (r.backups) state.backups = r.backups;
      renderSmartDns();
      renderBackups();
      updateHomeDnsSnippet();
      toast(r.message || (r.ok ? tr('DNS uygulandı ✓', 'DNS applied ✓') : tr('DNS uygulanamadı.', 'Could not apply DNS.')), r.ok ? 'ok' : 'warn');
    } catch (err) {
      toast(tr(`DNS uygulama hatası: ${err.message}`, `DNS apply error: ${err.message}`), 'warn');
    }
  }

  async function revertSmartDnsUI(toAuto = false) {
    toast(
      toAuto
        ? tr('Otomatik (DHCP) DNS moduna dönülüyor...', 'Switching back to Automatic (DHCP) DNS...')
        : tr('Önceki DNS yedeği geri yükleniyor...', 'Restoring previous DNS snapshot...')
    );
    try {
      const snapId = !toAuto && state.dnsStatus?.active_snapshot ? state.dnsStatus.active_snapshot.snapshot_id : '';
      const r = await apiPost('/api/dns/revert', { snapshot_id: snapId, to_auto: toAuto });
      if (r.status) state.dnsStatus = r.status;
      if (r.backups) state.backups = r.backups;
      renderSmartDns();
      renderBackups();
      updateHomeDnsSnippet();
      toast(r.message || (r.ok ? tr('DNS geri yüklendi ✓', 'DNS reverted ✓') : tr('DNS geri yüklenemedi.', 'Could not revert DNS.')), r.ok ? 'ok' : 'warn');
    } catch (err) {
      toast(tr(`DNS geri dönüş hatası: ${err.message}`, `DNS revert error: ${err.message}`), 'warn');
    }
  }

  function renderSmartDns() {
    const grid = $('#dnsStatusGrid');
    const list = $('#dnsProvidersList');
    const topBanner = $('#dnsTopPicksBanner');
    const pill = $('#dnsBenchMetaPill');
    const revSum = $('#dnsRevertSummary');
    const revSnapBtn = $('#dnsRevertSnapBtn');
    if (!grid || !list) return;

    const st = state.dnsStatus;
    if (!st) {
      grid.innerHTML = `<div class="spec-tile"><div class="spec-k">${tr('Ağ Durumu', 'Network Status')}</div><div class="spec-v">${tr('Okunuyor...', 'Detecting...')}</div></div>`;
      return;
    }

    const srvTxt = (st.servers && st.servers.length) ? st.servers.join(', ') : tr('Otomatik (ISS)', 'Auto (ISP)');
    const modeTxt = st.is_dhcp ? tr('Otomatik (DHCP)', 'Automatic (DHCP)') : tr('Statik (Özel)', 'Static (Custom)');
    const activeSnap = st.active_snapshot;

    grid.innerHTML = `
      <div class="spec-tile">
        <div class="spec-k">${tr('Aktif Bağdaştırıcı', 'Active Adapter')}</div>
        <div class="spec-v">${escHtml(st.adapter_name || tr('Bulunamadı', 'Not Found'))}</div>
        <div class="muted sm">${escHtml(st.connection_type || '')}${st.link_speed ? ` • ${escHtml(st.link_speed)}` : ''}</div>
      </div>
      <div class="spec-tile">
        <div class="spec-k">${tr('Mevcut IPv4 DNS', 'Current IPv4 DNS')}</div>
        <div class="spec-v" style="font-family:Consolas,monospace;font-size:13.5px;">${escHtml(srvTxt)}</div>
        <div class="muted sm">${escHtml(st.provider_name || '')}</div>
      </div>
      <div class="spec-tile">
        <div class="spec-k">${tr('DNS Yapılandırma Modu', 'DNS Mode')}</div>
        <div class="spec-v">${escHtml(modeTxt)}</div>
        <div class="muted sm">${escHtml(st.adapter_description || '')}</div>
      </div>
      <div class="spec-tile">
        <div class="spec-k">${tr('Geri Dönüş Yedeği', 'Revert Snapshot')}</div>
        <div class="spec-v">${activeSnap ? tr('Yedek Hazır ✓', 'Snapshot Ready ✓') : tr('%100 Geri Alınabilir', '100% Reversible')}</div>
        <div class="muted sm">${activeSnap ? escHtml(activeSnap.snapshot_id) : tr('Değişiklik öncesi otomatik alınır', 'Auto-created before apply')}</div>
      </div>`;

    if (revSnapBtn) {
      revSnapBtn.classList.toggle('hidden', !activeSnap);
    }
    if (revSum) {
      revSum.textContent = activeSnap
        ? tr(
            `Aktif DNS Yedeği: ${activeSnap.adapter_name} → ${activeSnap.is_dhcp ? 'Otomatik (DHCP)' : (activeSnap.servers || []).join(', ')}`,
            `Active DNS Snapshot: ${activeSnap.adapter_name} → ${activeSnap.is_dhcp ? 'Auto (DHCP)' : (activeSnap.servers || []).join(', ')}`
          )
        : tr(
            `Aktif bağdaştırıcı: ${st.adapter_name || '—'} • İstediğiniz zaman Otomatik (DHCP) DNS'e dönebilirsiniz.`,
            `Active adapter: ${st.adapter_name || '—'} • Switch back to Automatic (DHCP) DNS anytime.`
          );
    }

    const bench = state.dnsBenchmark;
    if (topBanner) {
      if (bench && bench.fastest) {
        const f1 = bench.fastest;
        const f2 = bench.runner_up;
        const curLine = bench.current_avg_ms != null
          ? tr(`Mevcut DNS (${bench.current_dns_ip}): ${bench.current_avg_ms} ms`, `Current DNS (${bench.current_dns_ip}): ${bench.current_avg_ms} ms`)
          : '';
        const f1Active = !st.is_dhcp && st.servers && st.servers[0] === f1.primary;
        topBanner.innerHTML = `
          <div class="dns-picks-pair">
            <div class="dns-pick-chip">
              <span class="title-with-ico">${ci('trophy')} ${tr('Konumun İçin En Hızlı #1', 'Fastest #1 for Your Location')}</span>
              <strong>${escHtml(f1.name)} • ${f1.avg_ms} ms</strong>
              <span>${escHtml(f1.primary)} / ${escHtml(f1.secondary)}</span>
            </div>
            ${f2 ? `
            <div class="dns-pick-chip">
              <span class="title-with-ico">${ci('medal')} ${tr('2. En Hızlı Alternatif', '#2 Fastest Runner-Up')}</span>
              <strong>${escHtml(f2.name)} • ${f2.avg_ms} ms</strong>
              <span>${escHtml(f2.primary)} / ${escHtml(f2.secondary)}</span>
            </div>` : ''}
            ${curLine ? `<span class="badge-pill cyan">${escHtml(curLine)}</span>` : ''}
          </div>
          <button type="button" class="${f1Active ? 'btn-glass-pill' : 'btn-neon-primary'}" ${f1Active ? 'disabled' : `data-apply-dns="${escHtml(f1.id)}" data-apply-dns-label="${escHtml(f1.name)}"`}>
            ${f1Active ? `${ci('check')} ${tr(`Aktif (${f1.name})`, `Active (${f1.name})`)}` : `${ci('sparkle')} ${tr(`En Hızlı #1 Uygula (${f1.name})`, `Apply Fastest #1 (${f1.name})`)}`}
          </button>`;
        topBanner.classList.remove('hidden');
      } else {
        topBanner.classList.add('hidden');
      }
    }

    if (pill) {
      pill.textContent = bench
        ? tr(`Test Edildi • ${bench.tested_at}`, `Tested • ${bench.tested_at}`)
        : tr('Canlı Test İçin Hazır', 'Ready for Live Test');
    }

    const rows = (bench && Array.isArray(bench.results) && bench.results.length)
      ? bench.results
      : (st.providers || []).map((p, idx) => ({ ...p, avg_ms: null, secondary_ms: null, reachable: null, rank: idx + 1, badge: `#${idx + 1}` }));

    const maxMs = Math.max(
      60,
      ...rows.map((r) => (r.avg_ms != null && r.reachable ? Number(r.avg_ms) : 0))
    );

    list.innerHTML = rows
      .map((r) => {
        const isCurrent = !st.is_dhcp && st.servers && st.servers[0] === r.primary;
        const hasMs = r.avg_ms != null && r.reachable;
        const msCls = !hasMs ? '' : (r.avg_ms <= 25 ? 'fast' : (r.avg_ms <= 60 ? 'mid' : 'slow'));
        const barPct = hasMs ? Math.max(10, Math.min(100, Math.round((1 - (r.avg_ms / (maxMs * 1.15))) * 100))) : 0;
        const rowCls = `${r.rank === 1 && hasMs ? 'rank-1' : ''} ${isCurrent ? 'is-active' : ''}`.trim();
        const badgeCls = r.rank === 1 && hasMs ? 'ok' : (r.rank === 2 && hasMs ? 'cyan' : (!r.reachable && r.reachable !== null ? 'danger' : ''));
        const rankIcon = r.rank === 1 && hasMs ? `${ci('trophy')} ` : (r.rank === 2 && hasMs ? `${ci('medal')} ` : '');
        const cleanBadge = stripLeadingIcon(r.badge || `#${r.rank}`);
        return `
          <div class="dns-row ${rowCls}">
            <div class="dns-prov-main">
              <div class="task-title">
                <span class="badge-pill ${badgeCls}">${rankIcon}${escHtml(cleanBadge)}</span>
                <span>${escHtml(r.name)}</span>
                ${isCurrent ? `<span class="badge-pill ok">${ci('check')} ${tr('Aktif', 'Active')}</span>` : ''}
              </div>
              <div class="dns-prov-ips">${escHtml(r.primary)}  •  ${escHtml(r.secondary)}</div>
              <div class="task-meta">${escHtml(r.tagline || '')}</div>
            </div>
            <div class="dns-meter-col">
              <div class="dns-ms-readout">
                <span class="muted sm">${tr('Çözümleme', 'Latency')}</span>
                <span class="dns-ms-val ${msCls}">${hasMs ? `${r.avg_ms} ms` : (r.reachable === false ? tr('Zaman Aşımı', 'Timeout') : '—')}</span>
              </div>
              <div class="dns-bar-track"><div class="dns-bar-fill" style="width:${barPct}%"></div></div>
              <div class="muted sm">${r.secondary_ms != null ? `${tr('İkincil:', '2nd:')} ${r.secondary_ms} ms • %${r.success_rate}` : tr('Test edilmedi', 'Not tested')}</div>
            </div>
            <button type="button" class="${isCurrent ? 'btn-glass-pill' : (r.rank === 1 && hasMs ? 'btn-neon-primary' : 'btn-glass-pill violet')}" ${isCurrent ? 'disabled' : `data-apply-dns="${escHtml(r.id)}" data-apply-dns-label="${escHtml(r.name)}"`}>
              ${isCurrent ? `${ci('check')} ${tr('Aktif', 'Active')}` : tr('Tek Tıkla Uygula', 'Apply in 1 Click')}
            </button>
          </div>`;
      })
      .join('');
    renderNetworkQualityCard();
  }

  // ==================== CONNECTION QUALITY (PING / JITTER / BUFFERBLOAT) & LOW-LATENCY ====================
  async function runConnectionQualityTestUI() {
    if (state.netQualityTesting) return;
    state.netQualityTesting = true;
    const btn = $('#netQualityTestBtn');
    const pill = $('#netQualityStatusPill');
    if (btn) btn.disabled = true;
    if (pill) {
      pill.className = 'badge-pill cyan';
      pill.textContent = tr('Tüm sunucular paralel taranıyor (Ping & Bufferbloat)...', 'Scanning all servers in parallel (Ping & Bufferbloat)...');
    }
    try {
      const diag = await apiPost('/api/network/quality/test', {
        scan_all: true,
        run_bufferbloat: true,
      });
      state.netQualityDiag = diag;
      if (diag.fastest && diag.fastest.target_ip) {
        state.netQualityTargetIp = diag.fastest.target_ip;
      } else if (diag.ping && diag.ping.target_ip) {
        state.netQualityTargetIp = diag.ping.target_ip;
      }
      if (diag.network_latency) state.netLatencyStatus = diag.network_latency;
      renderNetworkQualityCard();
      const top = diag.fastest || diag.ping;
      if (top && top.ok) {
        const b = diag.bufferbloat;
        const bloatNote = b && b.delta_ms != null ? ` • Bufferbloat +${b.delta_ms} ms (${b.grade_letter})` : '';
        toast(
          tr(
            `En Hızlı #1: ${top.target_name} (${top.avg_ms} ms • Jitter ${top.jitter_ms} ms)${bloatNote}`,
            `Fastest #1: ${top.target_name} (${top.avg_ms} ms • Jitter ${top.jitter_ms} ms)${bloatNote}`
          ),
          top.grade === 'good' ? 'ok' : (top.grade === 'bad' ? 'warn' : 'info')
        );
      }
    } catch (err) {
      toast(tr(`Bağlantı kalitesi testi başarısız: ${err.message}`, `Connection quality test failed: ${err.message}`), 'warn');
    } finally {
      state.netQualityTesting = false;
      if (btn) btn.disabled = false;
    }
  }

  async function applyLowLatencyModeUI() {
    toast(tr('TCP/IP Düşük Gecikme Modu uygulanıyor (önce BackupSnapshot yedeği alınıyor)...', 'Applying TCP/IP Low-Latency Mode (saving BackupSnapshot first)...'));
    try {
      const r = await apiPost('/api/network/latency/apply', {});
      if (r.status) state.netLatencyStatus = r.status;
      if (r.backups) state.backups = r.backups;
      renderNetworkQualityCard();
      renderBackups();
      toast(r.message || (r.ok ? tr('Düşük Gecikme Modu uygulandı.', 'Low-Latency Mode applied.') : tr('Uygulanamadı.', 'Could not apply.')), r.ok ? 'ok' : 'warn');
    } catch (err) {
      toast(tr(`Düşük Gecikme hatası: ${err.message}`, `Low-Latency error: ${err.message}`), 'warn');
    }
  }

  async function revertLowLatencyModeUI() {
    toast(tr('Ağ kayıt defteri ayarları eski / varsayılan değerlerine döndürülüyor...', 'Restoring network registry settings to previous / default values...'));
    try {
      const snapId = state.netLatencyStatus?.active_snapshot ? state.netLatencyStatus.active_snapshot.snapshot_id : '';
      const r = await apiPost('/api/network/latency/revert', { snapshot_id: snapId, to_defaults: !snapId });
      if (r.status) state.netLatencyStatus = r.status;
      if (r.backups) state.backups = r.backups;
      renderNetworkQualityCard();
      renderBackups();
      toast(r.message || (r.ok ? tr('Varsayılan ağ ayarlarına dönüldü.', 'Default network settings restored.') : tr('Geri alınamadı.', 'Could not restore.')), r.ok ? 'ok' : 'warn');
    } catch (err) {
      toast(tr(`Geri alma hatası: ${err.message}`, `Restore error: ${err.message}`), 'warn');
    }
  }

  function renderNetworkQualityCard() {
    const grid = $('#netQualityMetricsGrid');
    const visual = $('#netQualityVisualRow');
    const pill = $('#netQualityStatusPill');
    const fastestBanner = $('#netQualityFastestBanner');
    const targetsSec = $('#netQualityTargetsSection');
    const targetsList = $('#netQualityTargetsList');
    const targetsTitle = $('#netQualityTargetsTitle');
    const targetsHint = $('#netQualityTargetsHint');
    const paramsGrid = $('#netLatencyParamsGrid');
    const modeBadge = $('#netLatencyModeBadge');
    const footSum = $('#netLatencyFooterSummary');
    const applyBtn = $('#netLatencyApplyBtn');
    const revertBtn = $('#netLatencyRevertBtn');
    if (!grid) return;

    const nl = state.netLatencyStatus;
    const dnsSt = state.dnsStatus;
    const diag = state.netQualityDiag;
    const ranked = Array.isArray(diag?.targets_ranked) ? diag.targets_ranked : [];
    const fastest = diag?.fastest || ranked[0] || diag?.ping || null;
    const runnerUp = diag?.runner_up || ranked[1] || null;

    // Show metrics for the user's selected server row (defaults to #1 Fastest)
    const selectedPing = ranked.find((r) => r.target_ip === state.netQualityTargetIp) || fastest || diag?.ping || null;
    const ping = selectedPing;
    const bloat = diag?.bufferbloat || null;

    if (fastestBanner) {
      if (fastest && fastest.ok && fastest.avg_ms != null) {
        const fProvId = fastest.provider_id || '';
        const fActiveDns = Boolean(
          fProvId && dnsSt && !dnsSt.is_dhcp && Array.isArray(dnsSt.servers) && dnsSt.servers[0] === fastest.target_ip
        );
        fastestBanner.innerHTML = `
          <div class="dns-picks-pair">
            <div class="dns-pick-chip">
              <span class="title-with-ico">${ci('trophy')} ${tr('En Hızlı Ping Sunucusu #1', 'Fastest Ping Endpoint #1')}</span>
              <strong>${escHtml(fastest.target_name)} • ${fastest.avg_ms} ms</strong>
              <span>${escHtml(fastest.target_ip)} • Jitter ${fastest.jitter_ms} ms • ${tr('Kayıp', 'Loss')} ${state.lang === 'en' ? `${fastest.packet_loss_pct}%` : `%${fastest.packet_loss_pct}`}</span>
            </div>
            ${runnerUp && runnerUp.ok && runnerUp.avg_ms != null ? `
            <div class="dns-pick-chip">
              <span class="title-with-ico">${ci('medal')} ${tr('2. En Hızlı Alternatif', '#2 Fastest Alternative')}</span>
              <strong>${escHtml(runnerUp.target_name)} • ${runnerUp.avg_ms} ms</strong>
              <span>${escHtml(runnerUp.target_ip)} • Jitter ${runnerUp.jitter_ms} ms</span>
            </div>` : ''}
          </div>
          ${fProvId ? `
            <button type="button" class="${fActiveDns ? 'btn-glass-pill' : 'btn-neon-primary'}" ${fActiveDns ? 'disabled' : `data-apply-dns="${escHtml(fProvId)}" data-apply-dns-label="${escHtml(fastest.target_name)}"`}>
              ${fActiveDns ? `${ci('check')} ${tr(`Aktif DNS (${fastest.target_name})`, `Active DNS (${fastest.target_name})`)}` : `${ci('sparkle')} ${tr(`En Hızlı #1 DNS Uygula`, `Apply Fastest #1 DNS`)}`}
            </button>` : ''}`;
        fastestBanner.classList.remove('hidden');
      } else {
        fastestBanner.classList.add('hidden');
      }
    }

    if (pill && !state.netQualityTesting) {
      if (ping && ping.ok) {
        const pCls = ping.grade === 'good' ? 'ok' : (ping.grade === 'bad' ? 'danger' : 'warn');
        pill.className = `badge-pill ${pCls}`;
        pill.textContent = `${ping.grade_label} • ${ping.tested_at}`;
      } else {
        pill.className = 'badge-pill cyan';
        pill.textContent = tr('Test İçin Hazır', 'Ready to Test');
      }
    }

    const pingCls = !ping ? '' : (ping.avg_ms == null ? 'bad' : (ping.avg_ms <= 35 ? 'good' : (ping.avg_ms <= 75 ? 'warn' : 'bad')));
    const pingPct = ping && ping.avg_ms != null ? Math.max(10, Math.min(100, Math.round((1 - Math.min(ping.avg_ms, 140) / 150) * 100))) : 0;

    const jitCls = !ping ? '' : (ping.jitter_ms == null ? 'bad' : (ping.jitter_ms <= 5 ? 'good' : (ping.jitter_ms <= 15 ? 'warn' : 'bad')));
    const jitPct = ping && ping.jitter_ms != null ? Math.max(10, Math.min(100, Math.round((1 - Math.min(ping.jitter_ms, 30) / 35) * 100))) : 0;

    const lossCls = !ping ? '' : (ping.packet_loss_pct === 0 ? 'good' : (ping.packet_loss_pct < 3 ? 'warn' : 'bad'));
    const lossPctBar = ping ? Math.max(8, Math.round(100 - Math.min(100, ping.packet_loss_pct * 8))) : 0;

    const bloatCls = !bloat ? '' : (bloat.grade === 'good' ? 'good' : (bloat.grade === 'bad' ? 'bad' : 'warn'));
    const bloatPctBar = bloat && bloat.delta_ms != null ? Math.max(10, Math.min(100, Math.round((1 - Math.min(bloat.delta_ms, 100) / 110) * 100))) : 0;

    grid.innerHTML = `
      <div class="netq-tile ${pingCls}">
        <div class="netq-tile-top">
          <span class="spec-k">${tr('Ortalama Ping', 'Average Ping')}</span>
          <span class="muted sm">${ping ? escHtml(ping.target_ip) : '—'}</span>
        </div>
        <div class="netq-tile-val">${ping && ping.avg_ms != null ? `${ping.avg_ms} ms` : '—'}</div>
        <div class="netq-meter-track"><div class="netq-meter-fill" style="width:${pingPct}%"></div></div>
        <div class="muted sm">${ping && ping.min_ms != null ? `Min ${ping.min_ms} ms • Max ${ping.max_ms} ms` : tr('Testi başlatarak ölçün', 'Click Test to measure')}</div>
      </div>

      <div class="netq-tile ${jitCls}">
        <div class="netq-tile-top">
          <span class="spec-k">${tr('Jitter (Dalgalanma)', 'Jitter (Stability)')}</span>
          <span class="muted sm">±ms</span>
        </div>
        <div class="netq-tile-val">${ping && ping.jitter_ms != null ? `${ping.jitter_ms} ms` : '—'}</div>
        <div class="netq-meter-track"><div class="netq-meter-fill" style="width:${jitPct}%"></div></div>
        <div class="muted sm">${ping && ping.jitter_ms != null ? (ping.jitter_ms <= 5 ? tr('Çok kararlı paket akışı', 'Rock-solid packet pacing') : tr('Hafif dalgalanma algılandı', 'Noticeable RTT variance')) : tr('Ardışık 12 paket farkı', '12-packet variance')}</div>
      </div>

      <div class="netq-tile ${lossCls}">
        <div class="netq-tile-top">
          <span class="spec-k">${tr('Paket Kaybı', 'Packet Loss')}</span>
          <span class="muted sm">${ping ? `${ping.received}/${ping.sent}` : '—'}</span>
        </div>
        <div class="netq-tile-val">${ping ? (state.lang === 'en' ? `${ping.packet_loss_pct}%` : `%${ping.packet_loss_pct}`) : '—'}</div>
        <div class="netq-meter-track"><div class="netq-meter-fill" style="width:${lossPctBar}%"></div></div>
        <div class="muted sm">${ping ? (ping.lost === 0 ? tr('Kayıpsız iletim (0 kayıp)', 'Zero dropped packets') : tr(`${ping.lost} paket kayboldu`, `${ping.lost} packet(s) dropped`)) : tr('ICMP Echo doğrulaması', 'ICMP Echo verification')}</div>
      </div>

      <div class="netq-tile ${bloatCls}">
        <div class="netq-tile-top">
          <span class="spec-k">${tr('Bufferbloat (Yük Şişmesi)', 'Bufferbloat (Under Load)')}</span>
          ${bloat && bloat.grade_letter && bloat.grade_letter !== '—' ? `<span class="netq-grade-badge ${bloatCls}">${escHtml(bloat.grade_letter)}</span>` : ''}
        </div>
        <div class="netq-tile-val">${bloat && bloat.delta_ms != null ? `+${bloat.delta_ms} ms` : (bloat ? escHtml(bloat.classification) : '—')}</div>
        <div class="netq-meter-track"><div class="netq-meter-fill" style="width:${bloatPctBar}%"></div></div>
        <div class="muted sm">${bloat && bloat.loaded_avg_ms != null ? `${tr('Boşta', 'Idle')} ${bloat.idle_avg_ms} → ${tr('Yükte', 'Loaded')} ${bloat.loaded_avg_ms} ms` : tr('Paralel DL/UL yük farkı', 'Parallel DL/UL swell test')}</div>
      </div>`;

    if (visual) {
      if (ping && Array.isArray(ping.samples_ms) && ping.samples_ms.length) {
        const validNums = ping.samples_ms.filter((x) => x != null);
        const maxSample = Math.max(25, ...validNums);
        const barsHtml = ping.samples_ms
          .map((val, idx) => {
            if (val == null) {
              return `<div class="netq-spark-bar lost" title="#${idx + 1}: ${tr('Paket Kaybı', 'Dropped')}"></div>`;
            }
            const hPct = Math.max(14, Math.min(100, Math.round((val / maxSample) * 100)));
            return `<div class="netq-spark-bar" style="height:${hPct}%" title="#${idx + 1}: ${val} ms"></div>`;
          })
          .join('');
        const dlUlMeta = bloat && (bloat.download_mbps || bloat.upload_mbps)
          ? `<span class="badge-pill cyan">${bloat.download_mbps ? `DL ~${bloat.download_mbps} Mbps` : ''}${bloat.download_mbps && bloat.upload_mbps ? ' • ' : ''}${bloat.upload_mbps ? `UL ~${bloat.upload_mbps} Mbps` : ''}</span>`
          : '';
        visual.innerHTML = `
          <div class="netq-spark-wrap">
            <span class="spec-k">${tr(`Paket Gecikme Grafiği (${ping.samples_ms.length} Paket)`, `Packet RTT Timeline (${ping.samples_ms.length} Probes)`)}</span>
            <div class="netq-spark-bars">${barsHtml}</div>
            <span class="muted sm">${escHtml(ping.target_name)} (${escHtml(ping.target_ip)})</span>
          </div>
          <div class="netq-diag-box">
            <div class="netq-diag-head">
              <span class="badge-pill ${ping.grade === 'good' ? 'ok' : (ping.grade === 'bad' ? 'danger' : 'warn')}">${escHtml(ping.grade_label)}</span>
              ${bloat ? `<span class="badge-pill ${bloat.grade === 'good' ? 'ok' : (bloat.grade === 'bad' ? 'danger' : 'warn')}">${escHtml(bloat.classification)}</span>` : ''}
              ${dlUlMeta}
            </div>
            <div class="task-meta" style="color:#e2e8f0;">${escHtml(ping.summary)}</div>
            ${bloat && bloat.description ? `<div class="task-meta">${escHtml(bloat.description)}</div>` : ''}
          </div>`;
        visual.classList.remove('hidden');
      } else {
        visual.classList.add('hidden');
      }
    }

    // Ranked vertical list of ALL scanned servers (click to inspect, or apply as active DNS)
    if (targetsSec && targetsList) {
      if (ranked.length) {
        if (targetsTitle) {
          targetsTitle.textContent = tr(
            `Tüm Sunucular (${ranked.length}) — En Hızlıdan Yavaşa Ping Sıralaması`,
            `All Servers (${ranked.length}) — Ranked Fastest to Slowest`
          );
        }
        if (targetsHint) {
          targetsHint.textContent = tr(
            'Detayları görmek için bir satır seçin veya DNS olarak tek tıkla uygulayın',
            'Select any row to inspect its metrics, or apply it as your DNS in 1 click'
          );
        }
        const maxPingMs = Math.max(60, ...ranked.map((r) => (r.ok && r.avg_ms != null ? Number(r.avg_ms) : 0)));
        targetsList.innerHTML = ranked
          .map((r) => {
            const isSel = ping && r.target_ip === ping.target_ip;
            const hasMs = r.ok && r.avg_ms != null;
            const msCls = !hasMs ? 'slow' : (r.avg_ms <= 35 ? 'fast' : (r.avg_ms <= 75 ? 'mid' : 'slow'));
            const barPct = hasMs ? Math.max(12, Math.min(100, Math.round((1 - (r.avg_ms / (maxPingMs * 1.18))) * 100))) : 0;
            const rankBadgeCls = r.rank === 1 && hasMs ? 'ok' : (r.rank === 2 && hasMs ? 'cyan' : (!hasMs ? 'danger' : ''));
            const rankIcon = r.rank === 1 && hasMs ? `${ci('trophy')} ` : (r.rank === 2 && hasMs ? `${ci('medal')} ` : '');
            const provId = r.provider_id || '';
            const isCurDns = Boolean(
              provId && dnsSt && !dnsSt.is_dhcp && Array.isArray(dnsSt.servers) && dnsSt.servers[0] === r.target_ip
            );
            return `
              <div class="netq-target-row ${r.rank === 1 && hasMs ? 'rank-1' : ''} ${isSel ? 'is-selected' : ''}" data-select-netq-row="${escHtml(r.target_ip)}">
                <div class="netq-target-main">
                  <div class="task-title">
                    <span class="badge-pill ${rankBadgeCls}">${rankIcon}${escHtml(r.badge || `#${r.rank}`)}</span>
                    <span>${escHtml(r.target_name)}</span>
                    ${isCurDns ? `<span class="badge-pill ok">${ci('check')} ${tr('Aktif DNS', 'Active DNS')}</span>` : ''}
                  </div>
                  <div class="dns-prov-ips">${escHtml(r.target_ip)}${r.region ? ` • ${escHtml(r.region)}` : ''}</div>
                </div>
                <div class="netq-target-stats">
                  <div class="dns-ms-readout">
                    <span class="muted sm">Jitter ${hasMs ? `${r.jitter_ms} ms` : '—'} • ${tr('Kayıp', 'Loss')} ${state.lang === 'en' ? `${r.packet_loss_pct}%` : `%${r.packet_loss_pct}`}</span>
                    <span class="dns-ms-val ${msCls}">${hasMs ? `${r.avg_ms} ms` : tr('Zaman Aşımı', 'Timeout')}</span>
                  </div>
                  <div class="dns-bar-track"><div class="dns-bar-fill" style="width:${barPct}%"></div></div>
                  <div class="muted sm">${hasMs ? `Min ${r.min_ms} ms • Max ${r.max_ms} ms (${r.received}/${r.sent})` : tr('Erişilemedi', 'Unreachable')}</div>
                </div>
                <div class="netq-target-actions">
                  <button type="button" class="${isSel ? 'btn-glass-pill' : 'btn-glass-pill sm-pill'}" data-select-netq-ip="${escHtml(r.target_ip)}">
                    ${isSel ? `${ci('check')} ${tr('Seçili', 'Selected')}` : tr('Seç', 'Select')}
                  </button>
                  ${provId ? `
                    <button type="button" class="${isCurDns ? 'btn-glass-pill' : (r.rank === 1 && hasMs ? 'btn-neon-primary' : 'btn-glass-pill violet')}" ${isCurDns ? 'disabled' : `data-apply-dns="${escHtml(provId)}" data-apply-dns-label="${escHtml(r.target_name)}"`}>
                      ${isCurDns ? `${ci('check')} ${tr('Aktif', 'Active')}` : tr('DNS Uygula', 'Apply DNS')}
                    </button>` : ''}
                </div>
              </div>`;
          })
          .join('');
        targetsSec.classList.remove('hidden');
      } else {
        targetsSec.classList.add('hidden');
      }
    }

    // TCP/IP Low-Latency Registry Parameters & Buttons
    const isOpt = Boolean(nl?.is_optimized);
    const activeSnap = nl?.active_snapshot || null;
    if (modeBadge) {
      modeBadge.className = `badge-pill ${isOpt ? 'ok' : ''}`;
      modeBadge.innerHTML = isOpt
        ? `${ci('check')} ${tr('Düşük Gecikme Aktif', 'Low-Latency Active')}`
        : tr('Windows Varsayılanı', 'Windows Default');
    }
    if (paramsGrid) {
      const params = nl?.params || [];
      paramsGrid.innerHTML = params.length
        ? params
            .map((p) => `
              <div class="netq-param-row ${p.optimized ? 'opt' : ''}">
                <div>
                  <div class="netq-param-name">${escHtml(p.label)}</div>
                  <div class="netq-param-vals">${escHtml(p.name)}: ${escHtml(p.current_display)} → ${escHtml(p.target_display)}</div>
                </div>
                <span class="badge-pill ${p.optimized ? 'ok' : ''}">${p.optimized ? `${ci('check')} ${tr('Aktif', 'Active')}` : tr('Varsayılan', 'Default')}</span>
              </div>`)
            .join('')
        : `<div class="muted sm">${tr('Aktif ağ bağdaştırıcısı okunuyor...', 'Reading active network adapter...')}</div>`;
    }
    if (footSum) {
      footSum.textContent = activeSnap
        ? tr(
            `Aktif Ağ Yedeği: ${activeSnap.snapshot_id} (${activeSnap.adapter_name} • ${activeSnap.entries_count} anahtar)`,
            `Active Network Snapshot: ${activeSnap.snapshot_id} (${activeSnap.adapter_name} • ${activeSnap.entries_count} keys)`
          )
        : tr(
            `Aktif Bağdaştırıcı: ${nl?.adapter_name || '—'} • Değişiklik öncesi otomatik Snapshot oluşturulur.`,
            `Active Adapter: ${nl?.adapter_name || '—'} • Automatic Snapshot is created before changes.`
          );
    }
    if (applyBtn) {
      applyBtn.disabled = isOpt;
      applyBtn.className = isOpt ? 'btn-glass-pill' : 'btn-neon-primary';
      applyBtn.innerHTML = isOpt
        ? `${ci('check')} ${tr('Düşük Gecikme Aktif', 'Low-Latency Active')}`
        : `${ci('bolt')} ${tr('Düşük Gecikme Modunu Uygula', 'Apply Low-Latency Mode')}`;
    }
    if (revertBtn) {
      revertBtn.innerHTML = activeSnap
        ? `${ci('history')} ${tr('Önceki Ağ Yedeğine Dön', 'Restore Previous Network Snapshot')}`
        : `${ci('history')} ${tr('Varsayılan Ağ Ayarlarına Dön', 'Restore Default Network Settings')}`;
    }
  }

  function switchView(viewName) {
    if (viewName === 'errors') {
      state.activeTool = 'stutter';
      state.activeView = 'tools';
      $$('.page-view').forEach((v) => v.classList.toggle('active', v.dataset.view === 'tools'));
      $$('.dock-btn').forEach((b) => b.classList.toggle('active', b.dataset.nav === 'errors'));
      loadActiveTool();
      return;
    }
    state.activeView = viewName;
    $$('.page-view').forEach((v) => v.classList.toggle('active', v.dataset.view === viewName));
    const dockKey = (viewName === 'tools' && state.activeTool === 'stutter') ? 'errors' : viewName;
    $$('.dock-btn').forEach((b) => b.classList.toggle('active', b.dataset.nav === dockKey));
    if (viewName === 'dns') loadSmartDnsStatus();
    else if (viewName === 'cleanup') renderCleanup();
    else if (viewName === 'backups') renderBackups();
    else if (viewName === 'ai') renderAiCommands();
    else if (viewName === 'tools') loadActiveTool();
  }

  function renderAutoCapsuleBar() {
    const ac = state.autoCapsule || {};
    const enBtn = $('#autoCapEnableBtn');
    const pill = $('#autoCapStatusPill');
    const revChk = $('#autoCapRevertChk');
    const cdSel = $('#autoCapCooldownSel');
    const revNowBtn = $('#autoCapRevertNowBtn');
    if (!enBtn || !pill) return;

    enBtn.textContent = ac.enabled ? tr('Açık ✓', 'On ✓') : tr('Kapalı', 'Off');
    enBtn.classList.toggle('violet', !!ac.enabled);
    $$('[data-auto-mode]').forEach((b) => b.classList.toggle('active', b.dataset.autoMode === (ac.mode || 'suggest')));
    if (revChk) revChk.checked = ac.revert_enabled !== false;
    if (cdSel && ac.cooldown_sec) cdSel.value = String(ac.cooldown_sec);

    if (ac.active_snapshot_id && ac.trigger_app) {
      pill.innerHTML = `${ci('bolt')} ${escHtml(tr(`${ac.trigger_app} • Oto Aktif`, `${ac.trigger_app} • Auto Active`))}`;
      pill.className = 'badge-pill ok';
      if (revNowBtn) revNowBtn.classList.remove('hidden');
    } else if (!ac.enabled) {
      pill.textContent = tr('Duraklatıldı', 'Paused');
      pill.className = 'badge-pill';
      if (revNowBtn) revNowBtn.classList.add('hidden');
    } else {
      pill.textContent =
        ac.mode === 'auto'
          ? tr('Otomatik İzleniyor', 'Auto Watching')
          : tr('Öneri Modu Aktif', 'Suggest Mode');
      pill.className = 'badge-pill cyan';
      if (revNowBtn) revNowBtn.classList.add('hidden');
    }
  }

  function renderEcoQosBar() {
    const eq = state.ecoqos || { enabled: true, include_browsers: true, active: false, throttled_count: 0, groups: [] };
    const enBtn = $('#ecoQosEnableBtn');
    const pill = $('#ecoQosStatusPill');
    const brChk = $('#ecoQosBrowsersChk');
    const applyBtn = $('#ecoQosApplyNowBtn');
    const revBtn = $('#ecoQosRevertNowBtn');
    const metaRow = $('#ecoQosMetaRow');
    if (!enBtn || !pill) return;

    enBtn.textContent = eq.enabled ? tr('Açık ✓', 'On ✓') : tr('Kapalı', 'Off');
    enBtn.classList.toggle('violet', !!eq.enabled);
    if (brChk) brChk.checked = eq.include_browsers !== false;

    if (eq.active && eq.throttled_count > 0) {
      pill.innerHTML = `${ci('check')} ${escHtml(tr(`Aktif • ${eq.throttled_count} süreç frenli`, `Active • ${eq.throttled_count} throttled`))}`;
      pill.className = 'badge-pill ok';
      if (revBtn) revBtn.classList.remove('hidden');
      if (applyBtn) applyBtn.classList.add('hidden');
    } else if (!eq.enabled) {
      pill.textContent = tr('Kapalı', 'Off');
      pill.className = 'badge-pill';
      if (revBtn) revBtn.classList.add('hidden');
      if (applyBtn) applyBtn.classList.remove('hidden');
    } else {
      pill.textContent = tr('Oyun/Kurgu Kapsülünde Otomatik', 'Auto on Gaming/Editing');
      pill.className = 'badge-pill cyan';
      if (revBtn) revBtn.classList.add('hidden');
      if (applyBtn) applyBtn.classList.remove('hidden');
    }

    if (metaRow) {
      const groups = Array.isArray(eq.groups) ? eq.groups : [];
      if (eq.active && groups.length) {
        const chips = groups
          .slice(0, 5)
          .map((g) => `<span class="badge-pill">${escHtml(g.name)} ×${Number(g.count)}</span>`)
          .join('');
        metaRow.innerHTML = `<div class="ecoqos-chips">${chips}</div><span class="muted sm">${escHtml(tr('🛡 Oyunlar, Anti-Cheat & Discord/OBS korunur • Tek tıkla Geri Al', '🛡 Games, Anti-Cheat & Discord/OBS protected • 1-Click Revert'))}</span>`;
      } else {
        metaRow.innerHTML = `<span class="muted sm">${escHtml(tr('Oyun/Kurgu kapsülü açıldığında arka plan yardımcıları Windows Verimlilik Moduna alınır • Oyunlar, Anti-Cheat & Discord/OBS korunur.', 'Automatically puts background helpers into Windows Efficiency Mode on Gaming/Editing capsules • Games, Anti-Cheat & Discord/OBS protected.'))}</span>`;
      }
    }
  }

  function renderAll() {
    renderHome();
    renderAutoCapsuleBar();
    renderEcoQosBar();
    renderCleanup();
    renderBackups();
    renderAiCommands();
    if (state.activeView === 'dns') renderSmartDns();
    if (state.activeView === 'tools') loadActiveTool();
  }

  async function pollLive() {
    if (document.hidden) return;
    try {
      const d = await apiGet('/api/live');
      if (d.specs) state.specs = d.specs;
      if (d.gpu_temp_c != null) state.liveGpuTemp = Number(d.gpu_temp_c);
      if (d.gpu_power_w != null) state.liveGpuPower = Number(d.gpu_power_w);
      updateMetricsUI(d.metrics);
      updateGreeting();
      applyGlobalTheme(computeGlobalHealthMode().mode);
      syncOpenModalsHealth();
      updateRamBars(d.top_ram);
      state.isScanning = !!d.is_scanning;
      $('#scanMiniBar').style.width = `${d.scan_pct || 0}%`;
      $('#scanMiniPct').textContent = `${d.scan_pct || 0}%`;
      $('#scanMiniMsg').textContent = d.scan_msg || tr('Hazır', 'Ready');

      if (typeof d.guard_enabled === 'boolean') {
        state.guardEnabled = d.guard_enabled;
        syncGuardButton();
      }
      if (d.auto_capsule) {
        state.autoCapsule = d.auto_capsule;
        if (typeof d.active_capsule_id === 'string' && d.active_capsule_id !== state.activeCapsuleId) {
          state.activeCapsuleId = d.active_capsule_id;
          renderHome();
        }
        renderAutoCapsuleBar();
      }
      if (d.ecoqos) {
        state.ecoqos = d.ecoqos;
        renderEcoQosBar();
      }
      if (Array.isArray(d.anomalies)) {
        processIncomingAnomalies(d.anomalies, false);
      }

      if ((state.wasScanning && !d.is_scanning) || (!state.scan && d.has_scan)) {
        state.wasScanning = false;
        await refreshScanData();
        renderAll();
      } else if (d.is_scanning) {
        state.wasScanning = true;
      }
    } catch (_) {
      // ignore transient poll glitch
    }
  }

  // ==================== EVENT BINDINGS ====================
  function bindEvents() {
    // Bottom dock navigation
    $$('.dock-btn').forEach((b) => b.addEventListener('click', () => switchView(b.dataset.nav)));

    // Dummy Theme Preview Switcher (Auto / Good / Medium / Bad)
    $$('[data-theme-preview]').forEach((b) =>
      b.addEventListener('click', () => previewSystemTheme(b.dataset.themePreview))
    );

    // Instant <3ms TR / EN switch
    $$('.lang-btn').forEach((b) =>
      b.addEventListener('click', async () => {
        const next = b.dataset.lang;
        if (next === state.lang) return;
        state.lang = next;
        applyI18n();
        try {
          const r = await apiPost('/api/language', { lang: next });
          state.capsules = r.capsules || state.capsules;
          if (r.scan) state.scan = r.scan;
          if (r.cleanup_items) state.cleanupItems = r.cleanup_items;
          renderAll();
          loadSmartDnsStatus();
        } catch (_) {}
      })
    );

    // Motion pause/play control (WCAG 2.2.2) & automatic zero-GPU background sleep
    window.addEventListener('blur', () => {
      state.windowFocused = false;
      document.body.classList.add('win-inactive');
    });
    window.addEventListener('focus', () => {
      state.windowFocused = true;
      document.body.classList.remove('win-inactive');
    });
    document.addEventListener('visibilitychange', () => {
      if (document.hidden) {
        document.body.classList.add('win-inactive');
      } else if (state.windowFocused) {
        document.body.classList.remove('win-inactive');
      }
    });

    $('#motionToggleBtn').addEventListener('click', () => {
      state.motionPaused = !state.motionPaused;
      $('#motionToggleIcon').innerHTML = ci(state.motionPaused ? 'play' : 'pause');
      const mTxt = $('#motionToggleTxt');
      if (mTxt) {
        mTxt.textContent = state.motionPaused ? tr('Devam Et', 'Resume') : tr('Duraklat', 'Pause');
      }
    });

    // App Settings & Update Checker Modal
    function renderAutostartSection(st) {
      const badge = $('#autostartStateBadge');
      const btn = $('#autostartToggleBtn');
      const cmdEl = $('#autostartCmdPreview');
      if (!st) return;
      if (badge) {
        badge.className = `badge-pill ${st.enabled ? 'ok' : ''}`;
        badge.textContent = st.enabled
          ? tr('Etkin (Tepsi)', 'Enabled (Tray)')
          : tr('Kapalı', 'Off');
      }
      if (btn) {
        btn.className = st.enabled ? 'btn-glass-pill sm-pill' : 'btn-neon-primary sm-pill';
        btn.textContent = st.enabled ? tr('Kapat', 'Disable') : tr('Etkinleştir', 'Enable');
        btn.dataset.nextEnable = st.enabled ? '0' : '1';
      }
      if (cmdEl) {
        if (st.enabled && st.command) {
          cmdEl.textContent = st.command;
          cmdEl.classList.remove('hidden');
        } else {
          cmdEl.classList.add('hidden');
        }
      }
    }

    function renderUpdateResult(res) {
      const box = $('#updateResultBox');
      const dot = $('#appUpdateDot');
      if (!box || !res) return;
      if (dot) dot.classList.toggle('hidden', res.status !== 'update_available');
      const pillCls = res.status === 'update_available'
        ? 'warn'
        : (res.status === 'up_to_date' ? 'ok' : (res.status === 'error' ? 'danger' : 'cyan'));
      const pillTxt = res.status === 'update_available'
        ? tr(`Yeni: v${res.latest_version}`, `New: v${res.latest_version}`)
        : (res.status === 'up_to_date'
          ? tr('Güncel', 'Up to Date')
          : (res.status === 'not_configured' ? tr('Depo Yok', 'Not Set') : tr('Hata', 'Error')));
      const openBtnHtml = (res.status === 'update_available' && res.release_url)
        ? `<div><button type="button" class="btn-neon-primary sm-pill" id="openReleaseUrlBtn" data-release-url="${escHtml(res.release_url)}">${ci('external')} ${tr('İndirme Sayfasını Aç', 'Open Release Page')}</button></div>`
        : '';
      const notesHtml = res.release_notes
        ? `<div class="muted sm" style="white-space:pre-wrap;max-height:110px;overflow-y:auto;">${escHtml(res.release_notes)}</div>`
        : '';
      box.innerHTML = `
        <div class="task-title">
          <span class="badge-pill ${pillCls}">${escHtml(pillTxt)}</span>
          <span>${escHtml(res.message || '')}</span>
        </div>
        ${notesHtml}
        ${openBtnHtml}`;
      box.classList.remove('hidden');
      $('#openReleaseUrlBtn')?.addEventListener('click', async (ev) => {
        const url = ev.currentTarget.dataset.releaseUrl;
        if (!url) return;
        try {
          const r = await apiPost('/api/app/open-release', { url });
          toast(r.message || (r.ok ? tr('Açıldı.', 'Opened.') : tr('Açılamadı.', 'Failed.')), r.ok ? 'ok' : 'warn');
        } catch (err) {
          toast(err.message, 'warn');
        }
      });
    }

    function getAiProviderPreset(id) {
      const list = state.geminiConfig?.providers || [];
      return list.find((p) => p.id === id) || list[0] || null;
    }

    function populateAiModelSuggestions(models) {
      const dl = $('#aiModelSuggestions');
      if (!dl) return;
      dl.innerHTML = '';
      (models || []).forEach((m) => {
        const opt = document.createElement('option');
        opt.value = m;
        dl.appendChild(opt);
      });
    }

    function applyProviderFieldHints(preset, cfg) {
      if (!preset) return;
      populateAiModelSuggestions(preset.suggested_models || []);
      const baseRow = $('#aiBaseUrlRow');
      const baseInp = $('#aiBaseUrlInput');
      if (baseRow) baseRow.classList.toggle('hidden', !preset.allow_custom_url);
      if (baseInp && preset.allow_custom_url) {
        if (cfg && cfg.provider === preset.id && cfg.base_url) {
          baseInp.value = cfg.base_url;
        } else {
          baseInp.value = preset.default_base_url || '';
        }
      }
      const keyInp = $('#geminiApiKeyInput');
      if (keyInp) {
        if (cfg && cfg.provider === preset.id && cfg.masked_key) {
          keyInp.placeholder = tr(
            `Kayıtlı (${cfg.masked_key}) — değiştirmek için yeni anahtar yazın`,
            `Saved (${cfg.masked_key}) — enter new key to replace`
          );
        } else {
          keyInp.placeholder = preset.key_placeholder || tr('API Anahtarı', 'API Key');
        }
      }
      const getKeyTxt = $('#geminiGetKeyTxt');
      if (getKeyTxt) {
        getKeyTxt.textContent = preset.id === 'ollama'
          ? tr('Ollama İndir', 'Get Ollama')
          : tr(`${preset.short_label} Anahtar Al`, `Get ${preset.short_label} Key`);
      }
    }

    function syncAiEngineBadge(cfg) {
      if (!cfg) return;
      state.geminiConfig = cfg;
      const provShort = cfg.provider_short || 'AI';
      const badgeTxt = $('#aiModeBadgeTxt');
      if (badgeTxt) {
        badgeTxt.textContent = cfg.enabled
          ? tr(`YEREL + ${provShort.toUpperCase()} (${cfg.model})`, `LOCAL + ${provShort.toUpperCase()} (${cfg.model})`)
          : tr('ÇEVRİMDIŞI 80+ MOTOR', 'OFFLINE 80+ ENGINE');
      }
      const btnTxt = $('#aiGeminiBtnTxt');
      if (btnTxt) {
        btnTxt.textContent = cfg.enabled
          ? tr(`${provShort} Bağlı ✓`, `${provShort} Connected ✓`)
          : tr('AI API', 'AI API');
      }
      const stBadge = $('#geminiStatusBadge');
      if (stBadge) {
        stBadge.className = `badge-pill ${cfg.enabled ? 'ok' : (cfg.configured ? 'warn' : '')}`;
        const keyTag = cfg.masked_key ? ` • ${cfg.masked_key}` : (cfg.requires_key === false ? tr(' • Yerel', ' • Local') : '');
        stBadge.textContent = cfg.enabled
          ? tr(`${provShort} Bağlı${keyTag}`, `${provShort} Connected${keyTag}`)
          : (cfg.configured ? tr(`Duraklatıldı${keyTag}`, `Paused${keyTag}`) : tr('Çevrimdışı', 'Offline'));
      }
      const clearBtn = $('#geminiClearBtn');
      if (clearBtn) clearBtn.classList.toggle('hidden', !cfg.masked_key);

      const provSel = $('#aiProviderSel');
      if (provSel && Array.isArray(cfg.providers) && cfg.providers.length) {
        provSel.innerHTML = '';
        cfg.providers.forEach((p) => {
          const opt = document.createElement('option');
          opt.value = p.id;
          opt.textContent = p.label;
          provSel.appendChild(opt);
        });
        if (cfg.provider) provSel.value = cfg.provider;
      } else if (provSel && cfg.provider) {
        provSel.value = cfg.provider;
      }

      const modelInp = $('#aiModelInput');
      if (modelInp && cfg.model) modelInp.value = cfg.model;
      const modeSel = $('#geminiModeSel');
      if (modeSel && cfg.mode) modeSel.value = cfg.mode;
      const enChk = $('#geminiEnabledChk');
      if (enChk) {
        enChk.checked = Boolean(cfg.enabled);
        enChk.disabled = !cfg.configured;
      }
      const ctxChk = $('#geminiShareCtxChk');
      if (ctxChk) ctxChk.checked = cfg.share_context !== false;
      const keyInp = $('#geminiApiKeyInput');
      if (keyInp) keyInp.value = '';

      const preset = getAiProviderPreset(cfg.provider);
      applyProviderFieldHints(preset, cfg);
    }

    async function refreshGeminiConfig() {
      try {
        const cfg = await apiGet('/api/ai/config');
        syncAiEngineBadge(cfg);
      } catch (_) {}
    }
    refreshGeminiConfig();

    async function openAppLifecycleModal(focusSection = '') {
      const dlg = $('#appLifecycleModal');
      if (!dlg) return;
      $('#appLifecycleTitle').textContent = tr('Uygulama Ayarları & Güncelleme', 'App Settings & Updates');
      $('#appLifecycleSub').textContent = tr('Windows başlangıç tepsi modu, Harici AI API ve sürüm denetleyicisi', 'Windows silent tray startup, External AI API & release checker');
      $('#autostartCardTitle').textContent = tr('Windows ile Simge Durumunda Başlat', 'Start with Windows (Minimized to Tray)');
      $('#autostartCardDesc').textContent = tr(
        'Windows açıldığında pencere açmadan doğrudan sistem tepsisinde başlar; Canlı Koruma ve Otomatik Kapsül sessizce aktif kalır.',
        'Launches silently in the system tray at Windows boot so Live Guard and Auto-Capsule stay active with zero window clutter.'
      );
      $('#geminiCardTitle').textContent = tr('Harici AI API Bağlantısı (Opsiyonel)', 'External AI API Connection (Optional)');
      $('#geminiCardDesc').textContent = tr(
        'Gemini, xAI Grok, DeepSeek, OpenAI, Groq, Claude, OpenRouter, yerel Ollama veya herhangi bir OpenAI-uyumlu API anahtarınızı bağlayın. Anahtar yalnızca bu bilgisayarda saklanır.',
        'Connect Gemini, xAI Grok, DeepSeek, OpenAI, Groq, Claude, OpenRouter, local Ollama, or any OpenAI-compatible API key. Your key stays strictly local.'
      );
      $('#aiProviderLbl').textContent = tr('AI Sağlayıcı', 'AI Provider');
      $('#aiBaseUrlLbl').textContent = tr('API Base URL (OpenAI-Uyumlu)', 'API Base URL (OpenAI-Compatible)');
      $('#geminiSaveTxt').textContent = tr('Kaydet', 'Save');
      $('#geminiTestTxt').textContent = tr('Test Et', 'Test');
      $('#geminiClearTxt').textContent = tr('Anahtarı Sil', 'Remove Key');
      $('#geminiModelLbl').textContent = tr('Model Adı (Öneri seç veya serbest yaz)', 'Model Name (Pick preset or type any)');
      $('#geminiModeLbl').textContent = tr('Çalışma Modu', 'Routing Mode');
      $('#geminiEnabledLbl').textContent = tr('Harici AI Etkin', 'External AI Enabled');
      $('#geminiShareCtxLbl').textContent = tr('Anonim CPU/RAM/Disk özeti paylaş (kullanıcı adı/IP gönderilmez)', 'Share anonymized CPU/RAM/Disk summary (no username/IP)');
      const modeSel = $('#geminiModeSel');
      if (modeSel && modeSel.options.length >= 2) {
        modeSel.options[0].textContent = tr('Hibrit: Önce Çevrimdışı, Bulamazsa Harici AI (Önerilen)', 'Hybrid: Offline First, External AI Fallback (Recommended)');
        modeSel.options[1].textContent = tr('Her Sistem Sorusunda Harici AI', 'Use External AI for Every System Question');
      }
      const polEl = $('#geminiPolicyNotice');
      if (polEl) {
        polEl.textContent = tr(
          '🛡 Güvenlik & Politika Filtresi Her Zaman Etkin: Yalnızca PC/Windows konuları • Jailbreak & zararlı içerik engelli • Maks. 600 karakter • Harici AI maks. 10 istek/dk.',
          '🛡 Safety & Policy Filter Always Active: PC/Windows topics only • Jailbreak & unsafe content blocked • Max 600 chars • External AI max 10 req/min.'
        );
      }
      $('#updateCardTitle').textContent = tr('Güncelleme Denetleyicisi (GitHub Releases)', 'Update Checker (GitHub Releases)');
      $('#updateCardDesc').innerHTML = tr(
        'İsteğe bağlı olarak GitHub deponuzu (<code>kullanici/repo</code>) tanımlayıp tek tıkla yeni sürüm kontrolü yapabilirsiniz.',
        'Optionally enter your GitHub repository (<code>owner/repo</code>) to check for newer releases in 1 click.'
      );
      $('#checkUpdateBtnTxt').textContent = tr('Denetle', 'Check');
      $('#geminiTestResultBox')?.classList.add('hidden');
      if (!dlg.open) dlg.showModal();
      if (focusSection === 'gemini') {
        setTimeout(() => $('#geminiSettingsCard')?.scrollIntoView({ behavior: 'smooth', block: 'center' }), 80);
      }
      try {
        const [st, gcfg] = await Promise.all([
          apiGet('/api/app/lifecycle'),
          apiGet('/api/ai/config').catch(() => null),
        ]);
        if (st.version) $('#appVersionBadge').textContent = `v${st.version}`;
        if (st.autostart) renderAutostartSection(st.autostart);
        const inp = $('#updateRepoInput');
        if (inp && typeof st.update_repo === 'string') inp.value = st.update_repo;
        if (gcfg) syncAiEngineBadge(gcfg);
      } catch (err) {
        toast(err.message, 'warn');
      }
    }

    $('#appSettingsBtn')?.addEventListener('click', () => openAppLifecycleModal(''));
    $('#aiOpenGeminiSettingsBtn')?.addEventListener('click', () => openAppLifecycleModal('gemini'));

    $('#geminiGetKeyBtn')?.addEventListener('click', async () => {
      const selectedProv = $('#aiProviderSel')?.value || state.geminiConfig?.provider || 'gemini';
      const preset = getAiProviderPreset(selectedProv);
      const targetUrl = preset?.key_url || state.geminiConfig?.key_url || 'https://aistudio.google.com/apikey';
      try {
        const r = await apiPost('/api/ai/open-url', { url: targetUrl });
        toast(r.message || (r.ok ? tr('Sağlayıcı sayfası açıldı.', 'Opened provider page.') : tr('Açılamadı.', 'Failed.')), r.ok ? 'ok' : 'warn');
      } catch (err) {
        toast(err.message, 'warn');
      }
    });

    function detectUnambiguousProviderFromKey(rawKey) {
      const k = (rawKey || '').trim();
      if (k.startsWith('xai-')) return 'grok';
      if (k.startsWith('gsk_')) return 'groq';
      if (k.startsWith('sk-or-')) return 'openrouter';
      if (k.startsWith('sk-ant-')) return 'anthropic';
      if (k.startsWith('sk-proj-') || k.startsWith('sk-svcacct-')) return 'openai';
      if (/^sk-[0-9a-f]{32}$/.test(k)) return 'deepseek';
      if (k.startsWith('AIza') || k.startsWith('AQ.')) return 'gemini';
      return null;
    }

    $('#geminiApiKeyInput')?.addEventListener('input', (ev) => {
      const detected = detectUnambiguousProviderFromKey(ev.target?.value || '');
      const provSel = $('#aiProviderSel');
      if (detected && provSel && provSel.value !== detected && provSel.value !== 'custom') {
        const preset = getAiProviderPreset(detected);
        if (preset) {
          provSel.value = detected;
          const modelInp = $('#aiModelInput');
          if (modelInp) modelInp.value = preset.default_model;
          applyProviderFieldHints(preset, null);
          toast(tr(`${preset.short_label} anahtarı algılandı — sağlayıcı otomatik seçildi.`, `Detected ${preset.short_label} key — provider selected automatically.`), 'ok');
        }
      }
    });

    async function saveGeminiSettingsFromUi(extra = {}) {
      const box = $('#geminiTestResultBox');
      const provId = extra.provider || $('#aiProviderSel')?.value || 'gemini';
      const preset = getAiProviderPreset(provId);
      const rawKey = ($('#geminiApiKeyInput')?.value || '').trim();
      const payload = {
        provider: provId,
        model: ($('#aiModelInput')?.value || '').trim() || preset?.default_model || 'gemini-3.5-flash-lite',
        mode: $('#geminiModeSel')?.value || 'hybrid',
        share_context: Boolean($('#geminiShareCtxChk')?.checked),
        ...extra,
      };
      if (preset?.allow_custom_url) {
        const rawBase = ($('#aiBaseUrlInput')?.value || '').trim();
        if (rawBase && !extra.base_url) payload.base_url = rawBase;
      }
      if (rawKey && !extra.clear_key) payload.api_key = rawKey;
      try {
        const cfg = await apiPost('/api/ai/config', payload);
        syncAiEngineBadge(cfg);
        if (box && cfg.message) {
          box.className = `lifecycle-update-result ${cfg.ok === false ? 'is-warn' : 'is-ok'}`;
          box.textContent = cfg.message;
        }
        toast(cfg.message || tr('Kaydedildi.', 'Saved.'), cfg.ok === false ? 'warn' : 'ok');
        return cfg;
      } catch (err) {
        toast(err.message, 'warn');
        return null;
      }
    }

    $('#aiProviderSel')?.addEventListener('change', () => {
      const provId = $('#aiProviderSel')?.value || 'gemini';
      const preset = getAiProviderPreset(provId);
      const modelInp = $('#aiModelInput');
      if (modelInp && preset) modelInp.value = preset.default_model;
      applyProviderFieldHints(preset, null);
      saveGeminiSettingsFromUi({
        provider: provId,
        model: preset?.default_model || '',
        base_url: preset?.default_base_url || '',
      });
    });

    $('#geminiSaveBtn')?.addEventListener('click', () => saveGeminiSettingsFromUi({}));
    $('#geminiClearBtn')?.addEventListener('click', () => saveGeminiSettingsFromUi({ clear_key: true }));
    $('#aiModelInput')?.addEventListener('change', () => saveGeminiSettingsFromUi({}));
    $('#aiBaseUrlInput')?.addEventListener('change', () => saveGeminiSettingsFromUi({}));
    $('#geminiModeSel')?.addEventListener('change', () => saveGeminiSettingsFromUi({}));
    $('#geminiShareCtxChk')?.addEventListener('change', () => saveGeminiSettingsFromUi({}));
    $('#geminiEnabledChk')?.addEventListener('change', () => {
      saveGeminiSettingsFromUi({ enabled: Boolean($('#geminiEnabledChk')?.checked) });
    });

    $('#geminiTestBtn')?.addEventListener('click', async () => {
      const btn = $('#geminiTestBtn');
      const box = $('#geminiTestResultBox');
      if (btn) btn.disabled = true;
      if (box) {
        box.className = 'lifecycle-update-result';
        box.textContent = tr('AI API bağlantısı test ediliyor...', 'Testing AI API connection...');
      }
      try {
        const saved = await saveGeminiSettingsFromUi({});
        if (saved && saved.ok === false) return;
        const r = await apiPost('/api/ai/test', {});
        if (box) {
          box.className = `lifecycle-update-result ${r.ok ? 'is-ok' : 'is-warn'}`;
          box.textContent = r.message || (r.ok ? tr('Bağlantı başarılı!', 'Connected!') : tr('Bağlantı başarısız.', 'Connection failed.'));
        }
        toast(r.message || (r.ok ? tr('AI bağlantısı hazır!', 'AI connection ready!') : tr('Test başarısız.', 'Test failed.')), r.ok ? 'ok' : 'warn');
      } catch (err) {
        if (box) {
          box.className = 'lifecycle-update-result is-warn';
          box.textContent = err.message;
        }
        toast(err.message, 'warn');
      } finally {
        if (btn) btn.disabled = false;
      }
    });

    $('#autostartToggleBtn')?.addEventListener('click', async () => {
      const btn = $('#autostartToggleBtn');
      if (!btn) return;
      const nextEnable = btn.dataset.nextEnable === '1';
      btn.disabled = true;
      try {
        const r = await apiPost('/api/app/autostart', { enable: nextEnable });
        if (r.autostart) renderAutostartSection(r.autostart);
        toast(r.message || (r.ok ? tr('Güncellendi.', 'Updated.') : tr('İşlem başarısız.', 'Failed.')), r.ok ? 'ok' : 'warn');
      } catch (err) {
        toast(err.message, 'warn');
      } finally {
        btn.disabled = false;
      }
    });

    $('#checkUpdateBtn')?.addEventListener('click', async () => {
      const btn = $('#checkUpdateBtn');
      const repo = ($('#updateRepoInput')?.value || '').trim();
      if (btn) btn.disabled = true;
      try {
        const res = await apiPost('/api/app/update-check', { repo });
        renderUpdateResult(res);
      } catch (err) {
        toast(err.message, 'warn');
      } finally {
        if (btn) btn.disabled = false;
      }
    });

    // Live Anomaly Guard toggle & bottom-right test popup
    $('#guardToggleBtn').addEventListener('click', async () => {
      try {
        const r = await apiPost('/api/anomalies/toggle', {});
        state.guardEnabled = !!r.guard_enabled;
        syncGuardButton();
        toast(
          state.guardEnabled
            ? tr('Canlı Anomali Koruması AKTİF (ani kasma, ısı ve voltaj izleniyor).', 'Live Anomaly Guard ENABLED (monitoring lag, heat & voltage).')
            : tr('Canlı Anomali Koruması duraklatıldı.', 'Live Anomaly Guard paused.'),
          state.guardEnabled ? 'ok' : 'warn'
        );
      } catch (_) {}
    });

    $('#guardTestBtn').addEventListener('click', async () => {
      try {
        const r = await apiPost('/api/anomalies/test', {});
        if (r.anomalies) processIncomingAnomalies(r.anomalies, false);
      } catch (err) {
        toast(err.message, 'warn');
      }
    });

    // Smart Auto-Capsule Watcher Controls
    const pushEcoQosConfig = async (patch) => {
      try {
        const r = await apiPost('/api/ecoqos/config', patch);
        if (r.ecoqos) {
          state.ecoqos = r.ecoqos;
          renderEcoQosBar();
        }
      } catch (err) {
        toast(err.message, 'warn');
      }
    };
    $('#ecoQosEnableBtn')?.addEventListener('click', () => {
      const cur = state.ecoqos ? state.ecoqos.enabled !== false : true;
      pushEcoQosConfig({ enabled: !cur });
    });
    $('#ecoQosBrowsersChk')?.addEventListener('change', (e) => {
      pushEcoQosConfig({ include_browsers: !!e.target.checked });
    });
    $('#ecoQosApplyNowBtn')?.addEventListener('click', async () => {
      try {
        const r = await apiPost('/api/ecoqos/apply', { capsule_id: state.activeCapsuleId || 'manual' });
        if (r.ecoqos) {
          state.ecoqos = r.ecoqos;
          renderEcoQosBar();
        }
        toast(r.message || tr('EcoQoS uygulandı.', 'EcoQoS applied.'), 'ok');
      } catch (err) {
        toast(err.message, 'warn');
      }
    });
    $('#ecoQosRevertNowBtn')?.addEventListener('click', async () => {
      try {
        const r = await apiPost('/api/ecoqos/revert', {});
        if (r.ecoqos) {
          state.ecoqos = r.ecoqos;
          renderEcoQosBar();
        }
        toast(r.message || tr('EcoQoS geri alındı.', 'EcoQoS reverted.'), 'ok');
      } catch (err) {
        toast(err.message, 'warn');
      }
    });

    const pushAutoCapConfig = async (patch) => {
      try {
        const r = await apiPost('/api/auto-capsule/config', patch);
        if (r.auto_capsule) {
          state.autoCapsule = r.auto_capsule;
          renderAutoCapsuleBar();
        }
      } catch (err) {
        toast(err.message, 'warn');
      }
    };
    $('#autoCapEnableBtn')?.addEventListener('click', () => pushAutoCapConfig({ enabled: !state.autoCapsule.enabled }));
    $$('[data-auto-mode]').forEach((b) =>
      b.addEventListener('click', () => pushAutoCapConfig({ mode: b.dataset.autoMode }))
    );
    $('#autoCapRevertChk')?.addEventListener('change', (e) => pushAutoCapConfig({ revert_enabled: !!e.target.checked }));
    $('#autoCapCooldownSel')?.addEventListener('change', (e) => pushAutoCapConfig({ cooldown_sec: Number(e.target.value) || 60 }));
    $('#autoCapRevertNowBtn')?.addEventListener('click', async () => {
      try {
        const r = await apiPost('/api/auto-capsule/revert-now', {});
        if (r.auto_capsule) state.autoCapsule = r.auto_capsule;
        if (r.backups) state.backups = r.backups;
        if (typeof r.active_capsule_id === 'string') state.activeCapsuleId = r.active_capsule_id;
        renderAll();
        toast(r.message, r.ok ? 'ok' : 'warn');
      } catch (err) {
        toast(err.message, 'warn');
      }
    });

    // Top scan & status clicks
    $('#quickScanBtn').addEventListener('click', startRealScan);
    $('#hubRefreshBtn').addEventListener('click', startRealScan);
    $('#statusPillBtn').addEventListener('click', () => openAiSolutionModal(null));

    // Today's Maintenance Focus Card -> Interactive Goals Modal
    const focusCard = $('#focusGoalCard');
    focusCard.addEventListener('click', openFocusGoalsModal);
    focusCard.addEventListener('keydown', (e) => {
      if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); openFocusGoalsModal(); }
    });
    $('#runAllPendingGoalsBtn').addEventListener('click', async () => {
      const cats = state.scan ? (state.scan.quick_health || []) : [];
      const pending = cats
        .filter((c) => !(c.severity === 'clean' || c.status_level === 'ok' || state.completedGoals.has(c.cat_id)))
        .map((c) => c.cat_id);
      if (pending.length) {
        await executeMaintenanceGoals(pending, $('#runAllPendingGoalsBtn'));
      }
    });

    // Health Ring & KPI Health & Today Insight -> AI Streaming Pop-Up
    $('#healthRingCard').addEventListener('click', () => openAiSolutionModal(null));
    $('#openHealthAiBtn').addEventListener('click', () => openAiSolutionModal(null));
    $('#kpiHealthCard').addEventListener('click', () => openAiSolutionModal(null));
    $('#todayInsightCard').addEventListener('click', () => openAiSolutionModal(null));
    $('#homeSmartDnsCard')?.addEventListener('click', () => switchView('dns'));
    $('#homeErrorCenterCard')?.addEventListener('click', () => switchView('errors'));
    $('#homeErrorCenterCard')?.addEventListener('keydown', (e) => {
      if (e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        switchView('errors');
      }
    });
    $('#dnsRefreshBtn')?.addEventListener('click', () => loadSmartDnsStatus());
    $('#dnsBenchBtn')?.addEventListener('click', () => runSmartDnsBenchmarkUI());
    $('#dnsRevertSnapBtn')?.addEventListener('click', () => revertSmartDnsUI(false));
    $('#dnsRevertAutoBtn')?.addEventListener('click', () => revertSmartDnsUI(true));
    $('#dnsFlushBtn')?.addEventListener('click', async () => {
      try {
        const r = await apiPost('/api/dns/flush', {});
        toast(r.message || tr('DNS önbelleği temizlendi.', 'DNS cache flushed.'), r.ok ? 'ok' : 'warn');
      } catch (err) {
        toast(err.message, 'warn');
      }
    });
    $('#netQualityTestBtn')?.addEventListener('click', () => runConnectionQualityTestUI());
    $('#netLatencyApplyBtn')?.addEventListener('click', () => applyLowLatencyModeUI());
    $('#netLatencyRevertBtn')?.addEventListener('click', () => revertLowLatencyModeUI());
    $('#bannerFixNowBtn').addEventListener('click', () => openAiSolutionModal(null));
    $('#bannerAskAiBtn').addEventListener('click', () => switchView('ai'));

    // Hub sub-tabs (Quick Health | Capsules | Findings)
    $$('[data-hub-tab]').forEach((b) =>
      b.addEventListener('click', () => {
        const t = b.dataset.hubTab;
        $$('[data-hub-tab]').forEach((x) => x.classList.toggle('active', x === b));
        $$('.hub-sub').forEach((p) => p.classList.toggle('active', p.id === `hub-${t}`));
      })
    );

    // Quick Health 1-click fix
    $('#runQuickFixBtn').addEventListener('click', async () => {
      const ids = Array.from(state.qhSelected);
      if (!ids.length) return toast(tr('En az bir kategori seçin.', 'Select at least one category.'), 'warn');
      const wasAllDone = areAllGoalsCompleted();
      toast(tr('Hızlı Bakım uygulanıyor (otomatik yedek alınıyor)...', 'Running Quick Fix (taking automatic snapshot)...'));
      const r = await apiPost('/api/quick-health/run', { selected_ids: ids });
      state.backups = r.backups || state.backups;
      if (Array.isArray(r.completed_goals)) state.completedGoals = new Set(r.completed_goals);
      if (r.scan) state.scan = r.scan;
      toast(r.message, r.ok ? 'ok' : 'warn');
      await refreshScanData();
      renderAll();
      if (!wasAllDone && areAllGoalsCompleted()) {
        setTimeout(() => showGoalsCelebrationModal(r.message || ''), 280);
      }
    });

    // Bottom Quick Capsule Launcher
    $$('.mc-pill').forEach((p) =>
      p.addEventListener('click', () => {
        state.selectedLauncherCapsule = p.dataset.pickCap;
        $$('.mc-pill').forEach((x) => x.classList.toggle('active', x === p));
      })
    );
    $('#launchSelectedCapsuleBtn').addEventListener('click', () => runCapsuleAction(state.selectedLauncherCapsule));
    $('#previewSelectedCapsuleBtn')?.addEventListener('click', () =>
      openDryRunModal('capsule', { capsule_id: state.selectedLauncherCapsule })
    );
    $('#railCustomBtn')?.addEventListener('click', openCustomAppsModal);

    // Cleanup sub-tabs & buttons
    $$('[data-clean-tab]').forEach((b) =>
      b.addEventListener('click', () => openCleanupTab(b.dataset.cleanTab, false))
    );
    $('#devDisksRefreshBtn')?.addEventListener('click', () => loadCleanupDevDisks(true));

    $('#dlSelectRecBtn')?.addEventListener('click', () => {
      syncDownloadsFromScan(state.downloadsLifecycle, true);
      renderDownloadsLifecycle();
      toast(tr('Yalnızca eski ve kurulu eşleşen öneriler seçildi (yeni/proje dosyaları korundu).', 'Selected only old/installed recommendations (recent/project files protected).'), 'info');
    });

    $('#dlRefreshBtn')?.addEventListener('click', async () => {
      await refreshDownloadsLifecycle(false);
      toast(tr('İndirilenler yaşam döngüsü güncellendi.', 'Downloads lifecycle refreshed.'), 'ok');
    });

    $('#recycleDownloadsBtn')?.addEventListener('click', async () => {
      const sel = (state.downloadsLifecycle || []).filter((x) => state.downloadsSelected.has(x.item_id));
      if (!sel.length) return;
      const paths = sel.map((x) => x.path);
      const ids = sel.map((x) => x.item_id);
      const r = await apiPost('/api/downloads/recycle', { paths, item_ids: ids });
      if (Array.isArray(r.items)) syncDownloadsFromScan(r.items, false);
      if (r.scan) state.scan = r.scan;
      if (r.backups) state.backups = r.backups;
      renderAll();
      toast(
        r.moved > 0
          ? tr(`✓ ${r.moved} dosya (${r.freed_human}) Geri Dönüşüm Kutusuna taşındı ve günlüğe işlendi.`, `✓ Moved ${r.moved} files (${r.freed_human}) to Recycle Bin and logged.`)
          : tr('Dosyalar taşınamadı (açık/kilitli olabilir).', 'Could not move files (may be in use).'),
        r.moved > 0 ? 'ok' : 'warn'
      );
    });

    $('#cleanupScanBtn').addEventListener('click', async () => {
      toast(tr('C: diski çerez ve önbellekleri taranıyor...', 'Scanning C: cookies & caches...'));
      const d = await apiGet('/api/cleanup/scan');
      state.cleanupItems = d.items || [];
      state.cleanupSelected = new Set(state.cleanupItems.map((i) => i.item_id));
      state.backups = d.backups || state.backups;
      renderCleanup();
      toast(tr(`C: tarandı (${state.cleanupItems.length} kategori).`, `C: scanned (${state.cleanupItems.length} categories).`), 'ok');
    });

    $('#cleanupSelectAllBtn').addEventListener('click', () => {
      if (state.cleanupSelected.size === state.cleanupItems.length) state.cleanupSelected.clear();
      else state.cleanupSelected = new Set(state.cleanupItems.map((i) => i.item_id));
      renderCleanup();
    });

    $('#cleanupRunBtn').addEventListener('click', async () => {
      const ids = Array.from(state.cleanupSelected);
      if (!ids.length) return;
      toast(tr('Seçili C: dosyaları yedeklenerek temizleniyor...', 'Backing up & cleaning selected C: items...'));
      const r = await apiPost('/api/cleanup/clean', { item_ids: ids });
      state.cleanupItems = r.items || [];
      state.cleanupSelected = new Set(state.cleanupItems.map((i) => i.item_id));
      state.backups = r.backups || state.backups;
      renderCleanup();
      renderBackups();
      toast(
        r.moved > 0
          ? tr(`✓ ${r.moved} dosya (${r.freed_human}) temizlendi (Geri Alınabilir)!`, `✓ Cleaned ${r.moved} files (${r.freed_human} • Reversible)!`)
          : tr('Dosyalar açık tarayıcı tarafından kilitli olabilir.', 'Files may be locked by an open browser.'),
        r.moved > 0 ? 'ok' : 'warn'
      );
    });

    const undoLatestCleanup = async () => {
      const r = await apiPost('/api/cleanup/restore', {});
      state.cleanupItems = r.items || [];
      state.cleanupSelected = new Set(state.cleanupItems.map((i) => i.item_id));
      state.backups = r.backups || state.backups;
      renderCleanup();
      renderBackups();
      toast(r.message, r.ok ? 'ok' : 'warn');
    };
    $('#cleanupUndoTopBtn').addEventListener('click', undoLatestCleanup);
    $('#cleanupUndoFooterBtn').addEventListener('click', undoLatestCleanup);

    $('#recycleDupsBtn').addEventListener('click', async () => {
      const groups = state.scan ? state.scan.duplicate_groups : [];
      const paths = [], ids = [];
      for (const g of groups) {
        for (const c of g.copies) {
          if (state.dupSelected.has(c.item_id)) { paths.push(c.path); ids.push(c.item_id); }
        }
      }
      if (!paths.length) return;
      const r = await apiPost('/api/duplicates/recycle', { paths, item_ids: ids });
      if (r.scan) state.scan = r.scan;
      if (r.backups) state.backups = r.backups;
      renderAll();
      toast(tr(`✓ ${r.moved} kopya (${r.freed_human}) Geri Dönüşüm Kutusuna taşındı.`, `✓ Moved ${r.moved} copies (${r.freed_human}) to Recycle Bin.`), 'ok');
    });

    // Backups buttons
    $('#createManualSnapBtn').addEventListener('click', async () => {
      const r = await apiPost('/api/backups/create', {});
      state.backups = r.backups || state.backups;
      renderBackups();
      toast(tr('Yeni sistem yedeği kaydedildi!', 'New system snapshot saved!'), 'ok');
    });
    $('#openRecycleBinBtn').addEventListener('click', () => apiPost('/api/backups/open-recycle', {}));

    // AI Chat submit
    $('#aiChatForm').addEventListener('submit', async (e) => {
      e.preventDefault();
      const inp = $('#aiChatInput');
      const txt = inp.value.trim();
      if (!txt) return;
      inp.value = '';
      sendAiMessage(txt);
    });

    // Tools sub-tabs
    $$('#toolsSubTabs .pill-tab').forEach((b) =>
      b.addEventListener('click', () => {
        state.activeTool = b.dataset.tool;
        loadActiveTool();
      })
    );

    // Delegated dynamic clicks & checkboxes
    document.body.addEventListener('change', (e) => {
      const t = e.target;
      if (t.classList.contains('qh-check')) {
        if (t.checked) state.qhSelected.add(t.dataset.qhId);
        else state.qhSelected.delete(t.dataset.qhId);
      } else if (t.classList.contains('clean-check')) {
        if (t.checked) state.cleanupSelected.add(t.dataset.cleanId);
        else state.cleanupSelected.delete(t.dataset.cleanId);
        updateCleanupSummary();
      } else if (t.classList.contains('dup-check')) {
        if (t.checked) state.dupSelected.add(t.dataset.dupId);
        else state.dupSelected.delete(t.dataset.dupId);
        updateDupSummary();
      } else if (t.classList.contains('dl-check')) {
        if (t.checked) state.downloadsSelected.add(t.dataset.dlId);
        else state.downloadsSelected.delete(t.dataset.dlId);
        updateDownloadsSummary();
      }
    });

    document.body.addEventListener('click', async (e) => {
      const jumpEl = e.target.closest('[data-jump-view]');
      if (jumpEl) {
        switchView(jumpEl.dataset.jumpView);
        return;
      }
      const btn = e.target.closest('button');
      if (btn && btn.dataset.selectNetqIp) {
        state.netQualityTargetIp = btn.dataset.selectNetqIp;
        renderNetworkQualityCard();
        return;
      }
      if (!btn) {
        const netqRow = e.target.closest('[data-select-netq-row]');
        if (netqRow) {
          state.netQualityTargetIp = netqRow.dataset.selectNetqRow;
          renderNetworkQualityCard();
        }
        return;
      }
      if (btn.dataset.explainTopic) {
        openExplainModal({ topic: btn.dataset.explainTopic });
      } else if (btn.dataset.triggerManualSnap) {
        $('#createManualSnapBtn')?.click();
      } else if (btn.dataset.openRecycle) {
        $('#openRecycleBinBtn')?.click();
      } else if (btn.dataset.runGoal) {
        executeMaintenanceGoals([btn.dataset.runGoal], btn);
      } else if (btn.dataset.previewCapsule) {
        openDryRunModal('capsule', { capsule_id: btn.dataset.previewCapsule });
      } else if (btn.dataset.previewOpt) {
        openDryRunModal('optimizer', { opt_id: btn.dataset.previewOpt });
      } else if (btn.dataset.runCapsule) {
        runCapsuleAction(btn.dataset.runCapsule);
      } else if (btn.dataset.applyFinding) {
        openAiSolutionModal([btn.dataset.applyFinding]);
      } else if (btn.dataset.cleanSingle) {
        const r = await apiPost('/api/cleanup/clean', { item_ids: [btn.dataset.cleanSingle] });
        state.cleanupItems = r.items || [];
        state.cleanupSelected = new Set(state.cleanupItems.map((i) => i.item_id));
        state.backups = r.backups || state.backups;
        renderCleanup();
        renderBackups();
        toast(r.moved > 0 ? tr(`✓ ${r.moved} dosya (${r.freed_human}) temizlendi!`, `✓ Cleaned ${r.moved} files (${r.freed_human})!`) : tr('Dosyalar kilitli olabilir.', 'Files may be in use.'), r.moved > 0 ? 'ok' : 'warn');
      } else if (btn.dataset.undoClean) {
        const r = await apiPost('/api/cleanup/restore', { batch_id: btn.dataset.undoClean });
        state.cleanupItems = r.items || [];
        state.cleanupSelected = new Set(state.cleanupItems.map((i) => i.item_id));
        state.backups = r.backups || state.backups;
        renderCleanup();
        renderBackups();
        toast(r.message, r.ok ? 'ok' : 'warn');
      } else if (btn.dataset.purgeClean) {
        const r = await apiPost('/api/cleanup/purge', { batch_id: btn.dataset.purgeClean });
        state.backups = r.backups || state.backups;
        renderCleanup();
        renderBackups();
        toast(r.message, 'info');
      } else if (btn.dataset.recycleDl) {
        const r = await apiPost('/api/downloads/recycle', {
          paths: [btn.dataset.recycleDlPath],
          item_ids: [btn.dataset.recycleDl],
        });
        if (Array.isArray(r.items)) syncDownloadsFromScan(r.items, false);
        if (r.scan) state.scan = r.scan;
        if (r.backups) state.backups = r.backups;
        renderAll();
        toast(
          r.moved > 0
            ? tr(`✓ Dosya (${r.freed_human}) Geri Dönüşüm Kutusuna taşındı.`, `✓ Moved file (${r.freed_human}) to Recycle Bin.`)
            : tr('Dosya taşınamadı.', 'Could not move file.'),
          r.moved > 0 ? 'ok' : 'warn'
        );
      } else if (btn.dataset.recycleOne) {
        const r = await apiPost('/api/duplicates/recycle', { paths: [btn.dataset.recyclePath], item_ids: [btn.dataset.recycleOne] });
        if (r.scan) state.scan = r.scan;
        if (r.backups) state.backups = r.backups;
        renderAll();
        toast(tr('Dosya Geri Dönüşüm Kutusuna taşındı.', 'File moved to Recycle Bin.'), 'ok');
      } else if (btn.dataset.restoreSnap) {
        const r = await apiPost('/api/backups/restore', { snapshot_id: btn.dataset.restoreSnap });
        state.backups = r.backups || state.backups;
        if (typeof r.active_capsule_id === 'string') state.activeCapsuleId = r.active_capsule_id;
        if (Array.isArray(r.completed_goals)) state.completedGoals = new Set(r.completed_goals);
        if (r.scan) state.scan = r.scan;
        if (state.lastCapsuleDelta && state.lastCapsuleDelta.snapshot_id === btn.dataset.restoreSnap && r.ok) {
          state.lastCapsuleDelta = { ...state.lastCapsuleDelta, _reverted: true };
          renderCapsuleDeltaCard(state.lastCapsuleDelta);
        }
        renderAll();
        toast(r.message, r.ok ? 'ok' : 'warn');
      } else if (btn.dataset.deleteSnap) {
        const r = await apiPost('/api/backups/delete', { snapshot_id: btn.dataset.deleteSnap });
        state.backups = r.backups || state.backups;
        renderBackups();
      } else if (btn.dataset.sendCmd) {
        sendAiMessage(btn.dataset.sendCmd);
      } else if (btn.dataset.aiAct) {
        const act = btn.dataset.aiAct, pl = btn.dataset.aiPayload;
        if (act === 'nav') switchView(pl);
        else if (act === 'run_capsule') runCapsuleAction(pl);
        else if (act === 'open_health_modal') openAiSolutionModal(null);
        else if (act === 'start_scan') startRealScan();
        else if (act === 'send_prompt') sendAiMessage(pl);
        else if (act === 'apply_finding') openAiSolutionModal([pl]);
        else if (act === 'open_tool') {
          if (pl === 'storage') {
            switchView('cleanup');
            openCleanupTab('storage', false);
          } else {
            state.activeTool = pl;
            switchView('tools');
          }
        } else if (act === 'set_fan_profile') {
          const r = await apiPost('/api/tools/fan-profile', { profile: pl });
          toast(r.message, r.ok ? 'ok' : 'warn');
        } else if (act === 'open_ai_url') {
          try {
            const r = await apiPost('/api/ai/open-url', { url: pl });
            toast(r.message || (r.ok ? tr('Tarayıcıda açıldı.', 'Opened in browser.') : tr('Açılamadı.', 'Failed.')), r.ok ? 'ok' : 'warn');
          } catch (err) {
            toast(err.message, 'warn');
          }
        } else if (act === 'open_settings') {
          openAppLifecycleModal(pl || '');
        }
      } else if (btn.dataset.applyDns) {
        applySmartDnsUI(btn.dataset.applyDns, btn.dataset.applyDnsLabel || '');
      } else if (btn.dataset.applyOpt) {
        const r = await apiPost('/api/tools/optimizer/apply', { opt_id: btn.dataset.applyOpt });
        toast(r.message, 'ok');
        loadActiveTool();
      } else if (btn.dataset.fanProf) {
        const r = await apiPost('/api/tools/fan-profile', { profile: btn.dataset.fanProf });
        toast(r.message, r.ok ? 'ok' : 'warn');
        loadActiveTool();
      } else if (btn.dataset.drvProvider) {
        try {
          const r = await apiPost('/api/tools/driver-url', {
            provider: btn.dataset.drvProvider,
            device_name: btn.dataset.drvDev || '',
            category: btn.dataset.drvCat || '',
            official_url: btn.dataset.drvUrl || '',
            official_label: btn.dataset.drvLabel || '',
          });
          if (r.ok) {
            toast(
              r.message || tr(`✓ Açıldı: ${r.label || ''} (${r.url || ''})`, `✓ Opened: ${r.label || ''} (${r.url || ''})`),
              'ok'
            );
          } else {
            toast(r.error || tr('Resmi sürücü sayfası açılamadı.', 'Could not open official driver page.'), 'warn');
          }
        } catch (err) {
          toast(tr(`Bağlantı açılamadı: ${err.message}`, `Could not open link: ${err.message}`), 'warn');
        }
      } else if (btn.dataset.anomalyDismiss) {
        const aid = btn.dataset.anomalyDismiss;
        const card = btn.closest('.anomaly-popup');
        if (card) {
          card.classList.add('closing');
          setTimeout(() => card.remove(), 220);
        }
        apiPost('/api/anomalies/dismiss', { alert_id: aid }).catch(() => {});
      } else if (btn.dataset.anomalyFix) {
        const hint = btn.dataset.anomalyFix;
        const card = btn.closest('.anomaly-popup');
        if (card) card.remove();
        if (hint.startsWith('run_capsule:')) {
          runCapsuleAction(hint.slice('run_capsule:'.length));
        } else if (hint === 'open_tool:thermal') {
          state.activeTool = 'thermal';
          switchView('tools');
        } else if (hint === 'nav:cleanup') {
          switchView('cleanup');
        } else if (hint === 'nav:backups') {
          switchView('backups');
        } else {
          openAiSolutionModal(null);
        }
      }
    });

    // Exit confirmation dialog triggered by native window X button
    const exitDlg = $('#exitConfirmModal');
    if (exitDlg) {
      window.__openExitConfirm = () => {
        const titleEl = $('#exitConfirmTitle');
        const subEl = $('#exitConfirmSub');
        const pillsEl = $('#exitImpactPills');
        const descEl = $('#exitConfirmDesc');
        const cancelBtn = $('#exitCancelBtn');
        const trayBtn = $('#exitTrayBtn');
        const okBtn = $('#exitConfirmBtn');
        if (titleEl) {
          titleEl.textContent = tr(
            'Uygulamadan Çıkmak İstiyor musunuz?',
            'Are you sure you want to exit?'
          );
        }
        if (subEl) {
          subEl.textContent = tr(
            'Core Optimizer arka plan koruması durdurulacak',
            'Core Optimizer background protection will pause'
          );
        }
        if (pillsEl) {
          pillsEl.innerHTML = `
            <span class="exit-impact-chip">${ci('shield')} ${tr('Canlı Anomali Koruması', 'Live Anomaly Guard')}</span>
            <span class="exit-impact-chip">${ci('bolt')} ${tr('Otomatik Kapsül İzleyici', 'Auto-Capsule Watcher')}</span>
          `;
        }
        if (descEl) {
          descEl.innerHTML = tr(
            'Uygulamayı tamamen kapatırsanız yukarıdaki arka plan korumaları durdurulur. Sessizce çalışmaya devam etmesi için <strong>Simge Durumuna Küçült</strong> seçeneğini kullanabilirsiniz.',
            'Fully closing the app stops the background monitors above. Choose <strong>Minimize</strong> to keep protection running silently.'
          );
        }
        if (cancelBtn) cancelBtn.textContent = tr('İptal', 'Cancel');
        if (trayBtn) {
          trayBtn.innerHTML = `${ci('chevron-down')} <span>${tr('Simge Durumuna Küçült', 'Minimize to Tray')}</span> <span class="exit-rec-tag">${tr('Önerilen', 'Recommended')}</span>`;
        }
        if (okBtn) okBtn.innerHTML = `${ci('close')} ${tr('Evet, Kapat', 'Yes, Exit')}`;
        if (!exitDlg.open) {
          exitDlg.showModal();
        }
        return true;
      };

      exitDlg.addEventListener('close', () => {
        const choice = exitDlg.returnValue;
        exitDlg.returnValue = '';
        if (choice === 'minimize' || choice === 'tray') {
          apiPost('/api/window/minimize', {}).catch(() => {});
        } else if (choice === 'exit') {
          apiPost('/api/window/confirm-exit', {}).catch(() => {});
        }
      });
    }

    // Cleanly notify local Python host on window close
    window.addEventListener('beforeunload', () => {
      try {
        navigator.sendBeacon(`/api/shutdown?token=${encodeURIComponent(TOKEN)}`);
      } catch (_) {}
    });
  }

  async function sendAiMessage(txt) {
    appendChatBubble(tr('Sen', 'You'), txt, true);
    try {
      const r = await apiPost('/api/ai/chat', { message: txt });
      appendChatBubble('✦ Core Optimizer AI', r.reply, false, r.actions || [], true);
    } catch (err) {
      appendChatBubble('✦ Core Optimizer AI', `Error: ${err.message}`);
    }
  }

  // ==================== BOOTSTRAP ====================
  async function init() {
    window.hydrateIcons?.();
    loadDailyCompletedGoals();
    installDialogGuards();
    try { initCosmicCanvas(); } catch (e) { console.error('initCosmicCanvas failed:', e); }
    try { initNeuralOrb(); } catch (e) { console.error('initNeuralOrb failed:', e); }
    try { initAiOrbThree(); } catch (e) { console.error('initAiOrbThree failed:', e); }
    bindEvents();
    applyI18n();

    try {
      const boot = await apiGet('/api/bootstrap');
      state.lang = boot.lang || 'en';
      state.activeCapsuleId = boot.active_capsule_id || '';
      if (state.activeCapsuleId) {
        state.selectedLauncherCapsule = state.activeCapsuleId;
        $$('.mc-pill').forEach((x) => x.classList.toggle('active', x.dataset.pickCap === state.selectedLauncherCapsule));
      }
      if (Array.isArray(boot.completed_goals)) {
        state.completedGoals = new Set(boot.completed_goals);
      }
      state.customApps = boot.custom_apps || [];
      state.capsules = boot.capsules || [];
      state.drives = boot.drives || [];
      state.specs = boot.specs;
      state.scan = boot.scan;
      state.isScanning = !!boot.is_scanning;
      state.wasScanning = state.isScanning;
      state.cleanupItems = boot.cleanup_items || [];
      state.cleanupSelected = new Set(state.cleanupItems.filter((i) => i.default_selected).map((i) => i.item_id));
      state.backups = boot.backups || state.backups;
      state.guardEnabled = boot.guard_enabled !== false;
      if (boot.auto_capsule) state.autoCapsule = boot.auto_capsule;
      if (boot.ecoqos) state.ecoqos = boot.ecoqos;
      syncGuardButton();
      if (Array.isArray(boot.anomalies)) {
        processIncomingAnomalies(boot.anomalies, true);
      }
      updateMetricsUI(boot.metrics);
      applyI18n();
      syncGuardButton();
      loadSmartDnsStatus();
    } catch (err) {
      toast(`Bootstrap error: ${err.message}`, 'warn');
    }

    setInterval(pollLive, 2500);
    pollLive();
  }

  init();
})();
