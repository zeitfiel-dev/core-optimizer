/**
 * Core Optimizer — Clean, Lightweight, Bilingual (EN / TR) Desktop Frontend
 * Zero canvas loops, zero AI branding, opt-in Power Plan consent, true Original Baseline restore.
 */
(() => {
  'use strict';

  const TOKEN = new URLSearchParams(window.location.search).get('token') || '';
  const $ = (id) => document.getElementById(id);

  // ==================== BILINGUAL DICTIONARY (100% PURE EN & TR) ====================
  const I18N = {
    en: {
      btn_scan: 'Scan PC',
      btn_scanning: 'Scanning...',
      btn_close: 'Close',
      btn_cancel: 'Cancel',
      btn_done: 'Done',
      btn_refresh: 'Refresh',
      btn_apply: 'Apply',
      btn_apply_selected: 'Apply Selected',
      btn_approve_fix: 'Apply Fix',
      btn_inspect: "Inspect & Fix",
      btn_fix: 'Fix',
      btn_go_section: 'Go to section',
      btn_review_apply: 'Review & Apply',
      btn_active_reconfig: 'Active — Reconfigure',
      btn_restore_original: 'Restore Original',
      btn_restore: 'Restore',
      btn_delete: 'Delete',
      btn_purge: 'Delete Backup',
      btn_open_folder: 'Open Folder',
      btn_copy: 'Copy',
      btn_save_desktop: 'Save to Desktop',
      btn_export: 'Export',
      btn_check: 'Check',
      btn_enable: 'Enable',
      btn_disable: 'Disable',
      btn_yes: 'Yes',
      btn_no: 'No',

      kpi_cpu: 'CPU Load',
      kpi_ram: 'Memory (RAM)',
      kpi_disk: 'Disk C: Free',
      kpi_health: 'System Health',
      kpi_live: 'Live',
      kpi_in_use: 'In use',
      kpi_system_drive: 'System drive',
      status_scanning: 'Scanning...',
      scan_done_toast: 'System scan complete — Health Score: {score}/100',
      scan_c_starting: 'Scanning drive C:, caches, and SSD health...',
      scan_c_done_toast: 'Drive C: rescan complete — {n} item(s) refreshed.',
      status_good: 'Healthy',
      status_fair: 'Needs attention',
      status_poor: 'Action recommended',
      issues_found: '{n} fix(es) ready',
      no_issues: 'No urgent issues',

      modes_title: 'Performance Modes',
      modes_sub: 'Automatically balances system resources for your active workloads, or switch profiles manually anytime.',
      sf_title: 'Smart Optimization',
      sf_pill_on: 'Smart Optimization: On',
      sf_pill_off: 'Smart Optimization: Off',
      sf_sub: 'Dynamically optimizes system resources to match the real-time demands of your active apps and games, then seamlessly restores defaults when you finish.',
      sf_watching: 'Watching',
      sf_active_app: 'Focused: {app}',
      sf_off_badge: 'Off',
      sf_configure: 'Configure',
      sf_revert_now: 'Restore Now',
      sf_modal_title: 'Smart Optimization',
      sf_modal_sub: 'Workload-aware real-time resource focus with automatic restore',
      sf_safety_note: 'Power Plan, voltage, and BIOS fan curves are never modified. Game executables are never altered (Anti-Cheat safe).',
      sf_mode_label: 'Trigger Behavior',
      sf_mode_sub: 'Apply automatically when detected or ask first.',
      sf_mode_auto: 'Auto Apply (Recommended)',
      sf_mode_suggest: 'Suggest Only',
      sf_autorevert_title: 'Auto-Restore on Exit',
      sf_autorevert_sub: 'Restore desktop effects & background priority 12s after the app closes.',
      sf_custom_title: 'Custom Tracked Apps (.exe)',
      sf_custom_sub: 'Games and resource-intensive applications are recognized automatically. Optionally add custom executable (.exe) names below:',
      sf_custom_add: 'Add',
      sf_saved_toast: 'Smart Optimization updated.',
      mode_active_pill: 'Active: {name}',
      home_issues_title: 'System Scan Summary',
      home_tools_title: 'Featured & Quick Tools',
      badge_featured: 'Featured',
      hero_dns_title: 'Smart DNS & Latency',
      hero_stutter_title: 'Stutter & Crash Center',
      btn_review_all: 'Review All',
      all_clear_msg: 'All 6 scanned areas look healthy — no urgent fixes needed.',
      scan_pill_running: 'Scanning {pct}%',
      scan_pill_fixes: '6 areas • {n} fixable',
      scan_pill_clean: '6 areas • All clean',
      scan_live_intro: 'Checking 6 system areas for cache clutter, startup lag, and health issues:',
      scan_step_metrics: 'CPU, RAM & Disk Health',
      scan_step_junk: 'Temp & Browser Caches',
      scan_step_dl: 'Old Downloads & Installers',
      scan_step_dups: 'Disk & SSD Space',
      scan_step_security: 'Windows Security',
      scan_step_startup: 'Startup Apps & Boot Load',
      scan_step_bg: 'Background Services & Security',
      scan_st_done: 'Checked ✓',
      scan_st_active: 'Scanning...',
      scan_st_wait: 'Queued',
      scan_audit_clean: 'Clean ✓',
      scan_audit_none: 'None ✓',
      scan_audit_apps: '{n} apps',
      scan_audit_svcs: '{n} services',
      scan_audit_def_on: 'Defender On',
      scan_audit_def_off: 'Defender Off',
      scan_fixable_heading: 'Fixable Findings ({n})',
      qt_storage_sub: 'Temp & browser caches',
      qt_dns_sub: 'Find fastest DNS & lower ping',
      qt_startup_sub: 'Boot apps & speed',
      qt_errors_sub: 'Find root cause of lag & crashes',

      nav_home: 'Overview',
      nav_cleanup: 'Storage',
      nav_dns: 'Smart DNS',
      nav_errors: 'Error Center',
      nav_backups: 'Backups',
      nav_tools: 'Apps',
      nav_system: 'System',

      dns_title: 'Smart DNS & Network',
      dns_sub: 'Measures DNS domain-lookup speed (first connection response) and applies with automatic backup.',
      btn_dns_flush: 'Flush DNS',
      btn_dns_bench: 'Test DNS Speed',
      dns_list_title: 'DNS Providers',
      dns_ready_pill: 'Ready',
      dns_testing: 'Testing...',
      dns_loading_title: 'Listing DNS providers & checking network...',
      dns_loading_sub: 'Detecting your active network adapter and preparing latency tests.',
      dns_safe_note: 'Your previous DNS settings are saved before any change.',
      btn_dns_revert_snap: 'Restore Previous DNS',
      btn_dns_revert_auto: 'Reset to Automatic (DHCP)',
      dns_adapter: 'Active Adapter',
      dns_current: 'Current DNS',
      dns_mode: 'Configuration',
      dns_dhcp: 'Automatic (DHCP)',
      dns_static: 'Manual DNS',
      dns_fastest_pick: 'Fastest DNS for your connection: {name} ({ms} ms)',
      dns_apply_fastest: 'Apply Fastest',
      dns_active_tag: 'Active',
      dns_btn_active: 'Active ✓',
      dns_rank_best: 'Fastest',
      dns_qual_excellent: 'Excellent',
      dns_qual_good: 'Good',
      dns_qual_moderate: 'Moderate',
      dns_qual_slow: 'Slow',
      dns_qual_unreach: 'Unreachable',
      dns_qual_measuring: 'Measuring...',

      netq_title: 'Connection Quality & Low-Latency Mode',
      netq_sub: 'Independent of DNS — measures live ICMP ping, jitter, bufferbloat, and tunes Windows TCP/IP packet flow.',
      netq_ready_pill: 'Ready',
      btn_netq_test: 'Run Quality Test',
      netq_servers_title: 'Servers Ranked by Ping',
      netq_tcp_title: 'Windows TCP/IP Low-Latency Mode',
      btn_netq_apply: 'Apply Low-Latency',
      btn_netq_revert: 'Restore Defaults',
      netq_optimized: 'Low-Latency Active',
      netq_standard: 'Windows Default',
      netq_ping: 'Avg Ping',
      netq_jitter: 'Jitter',
      netq_loss: 'Packet Loss',
      netq_bloat: 'Bufferbloat',
      netq_no_test: 'Click "Run Quality Test" to measure ping, jitter, and packet loss.',

      cleanup_title: 'Storage & Cleanup',
      cleanup_sub: 'Clean temporary and browser caches on C: with automatic backup. Documents are never touched.',
      btn_sel_all: 'Select All',
      btn_sel_none: 'Clear Selection',
      btn_undo_last: 'Undo Last',
      btn_scan_c: 'Rescan C:',
      tab_cookies: 'Caches & Temp',
      tab_storage: 'Disk & SSD Health',
      tab_dups: 'Duplicate Files',
      tab_downloads: 'Old Downloads',
      tab_devdisks: 'Dev Caches',
      cleanup_safe_note: 'Cleaned files are backed up first and can be restored anytime.',
      btn_undo: 'Undo',
      btn_clean_now: 'Clean Selected',
      btn_cleaning: 'Cleaning...',
      recycled_summary: 'Moved {n} file(s) ({size}) to Recycle Bin.',
      recycled_none: 'Selected files could not be moved to Recycle Bin (in use or already removed).',
      dup_safe_note: 'Selected copies are moved to the Windows Recycle Bin, not permanently deleted.',
      btn_recycle_dups: 'Move to Recycle Bin',
      btn_dl_select_rec: 'Select Recommended',
      dl_safe_note: 'Selected files are moved safely to the Windows Recycle Bin.',
      devdisks_title: 'Developer & Local Model Caches (Read-Only)',
      devdisks_sub: 'Inspect Ollama, HuggingFace, WSL2, npm, and Docker disk usage.',
      selected_summary: '{n} selected ({size})',
      nothing_selected: 'Nothing selected',
      empty_cleanup: 'No temporary cache items found right now.',
      empty_dups: 'No duplicate files found on drive C:.',
      empty_downloads: 'No forgotten or unopened files found in Downloads for this period.',
      dl_filter_30: '30+ days unopened',
      dl_filter_60: '60+ days',
      dl_filter_14: '14+ days',
      dl_filter_all: 'All files',
      dl_stats_summary: '{n} file(s) • {size}',
      ctx_show_location: 'Show in Folder',
      ctx_copy_path: 'Copy File Path',
      ctx_path_copied: 'File path copied to clipboard.',
      ctx_recycle_one: 'Move to Recycle Bin',
      empty_devdisks: 'No large developer caches detected.',
      cookie_warn_tag: 'Signs out sites',
      protected_tag: 'Protected',

      backup_title: 'Backups & Restore',
      backup_sub: 'Every setting change and cleanup creates a restore point automatically.',
      btn_manual_snap: 'Create Backup',
      btn_recycle_bin: 'Recycle Bin',
      value_ledger_title: 'Activity Summary',
      val_freed: 'Space Freed',
      val_modes: 'Modes Applied',
      val_startup: 'Startup Tweaks',
      val_snaps: 'Total Backups',
      snap_list_title: 'Settings Snapshots',
      undo_list_title: 'Cleaned File Backups',
      empty_snaps: 'No setting snapshots yet.',
      empty_vault: 'No cleaned file backups yet.',
      reverted_tag: 'Restored',
      purged_tag: 'Deleted',

      tool_stutter: 'Error Center',
      tool_startup: 'Startup Apps',
      tool_uninstaller: 'App Uninstaller',
      tool_specs: 'Hardware',
      tool_thermal: 'Temperatures',
      tool_drv: 'Drivers',
      tool_sys: 'System Integrity',
      tool_bloat: 'Background Load',
      tool_opt: 'Tweaks',

      uninst_title: 'App Uninstaller',
      uninst_sub: 'Uninstall apps cleanly, scan leftover files & registry keys, or force-remove stubborn entries.',
      uninst_desktop: 'Desktop',
      uninst_store: 'Microsoft Store',
      uninst_search_ph: 'Type to filter programs...',
      uninst_col_name: 'Program Name',
      uninst_col_size: 'Size',
      uninst_col_date: 'Installed On',
      uninst_footer_total: '{n} programs of {size} total size',
      uninst_footer_hint: 'Right-click or use buttons • Double-click to uninstall',
      uninst_empty: 'No matching installed applications found.',
      uninst_btn_uninstall: 'Uninstall',
      uninst_btn_force: 'Force Removal',
      uninst_btn_scan_lo: 'Scan Leftovers',
      uninst_btn_folder: 'Install Folder',
      uninst_btn_copy_reg: 'Copy Registry Path',
      uninst_reg_copied: 'Registry path copied to clipboard.',
      uninst_protected_badge: 'System / Driver',
      uninst_launching: 'Launching official uninstaller for "{name}" — waiting for it to finish...',
      uninst_scanning_force: 'Scanning install folder, AppData, and registry for "{name}"...',
      uninst_modal_post: 'Leftover Scan — {name}',
      uninst_modal_force: 'Force Removal — {name}',
      uninst_perm_notice: 'Permanent deletion: Selected folders, files, and registry keys are deleted directly (no Recycle Bin or backup).',
      uninst_kill_procs: 'Close running processes in app folder: {procs}',
      uninst_rescan: 'Rescan Leftovers',
      uninst_purge_btn: 'Delete Selected Permanently',
      uninst_purging: 'Deleting permanently...',
      uninst_no_leftovers: 'No leftover files or registry entries found — completely clean!',
      uninst_sel_summary: '{n} selected ({fs} file/folder, {reg} registry)',
      uninst_none_selected: 'Select at least one leftover item to delete.',
      uninst_kind_folder: 'Folder',
      uninst_kind_file: 'File',
      uninst_kind_reg: 'Registry',

      fix_modal_title: 'Review & Fix',
      dryrun_title: 'Confirm Mode Changes',
      dryrun_sub: 'Choose which settings to apply. Unchecked items will NOT be modified.',
      dryrun_optin_badge: 'Opt-in (Unchecked)',
      dryrun_optimal_badge: 'Already optimal',
      dryrun_will_change: 'Will update',
      dryrun_meta_orig: 'Your original Windows settings are saved automatically. You can restore them anytime with "Restore Original".',
      dryrun_none_selected: 'Select at least one item to apply.',
      dryrun_select_all: 'Select All',
      dryrun_select_safe: 'Recommended Only',
      dryrun_saved_note: 'Restored your last selection for this mode.',

      explain_what: 'What is this?',
      explain_impact: 'What happens if changed?',
      explain_undo: 'Can it be reversed?',

      diag_title: 'Diagnostic Report',
      diag_sub: 'Privacy-safe summary (usernames, IPs, and SIDs removed).',
      diag_copied: 'Copied to clipboard.',

      settings_title: 'Settings',
      settings_sub: 'Appearance, language, startup behavior, and updates',
      set_theme_title: 'Appearance',
      set_theme_sub: 'Choose Dark Emerald (default), Warm Cream Light, or follow Windows.',
      set_lang_title: 'Language',
      set_lang_sub: 'Follows your Windows language automatically, or choose manually.',
      lang_auto: 'Automatic (Windows)',
      theme_light: 'Light',
      theme_dark: 'Dark',
      theme_system: 'System',
      set_guard_title: 'Live Anomaly Alerts',
      set_guard_sub: 'Warn when CPU, RAM, or temperatures spike unexpectedly.',
      guard_on: 'Enabled',
      guard_off: 'Disabled',
      set_autostart_title: 'Start with Windows (Tray)',
      set_autostart_sub: 'Launch minimized in the system tray at login.',
      autostart_on: 'On',
      autostart_off: 'Off',
      ecoqos_title: 'EcoQoS Background Throttling',
      ecoqos_sub: 'Lower CPU priority of idle browser/helper processes during Gaming & Work modes.',
      set_update_title: 'Check for Updates (GitHub)',
      set_update_sub: 'Optional repository (owner/repo) to check for newer releases.',
      set_diag_title: 'Diagnostic Report',
      set_diag_sub: 'Export a privacy-redacted system summary.',

      exit_title: 'Close Core Optimizer?',
      exit_desc: 'Are you sure you want to exit the application?',
      exit_recycle_note: 'You moved {n} item(s) ({size}) to the Recycle Bin during this session. Review them if you want — to actually free disk space, you can empty the Recycle Bin before exiting.',
      exit_recycle_extra: 'Your Windows Recycle Bin currently holds {bn} item(s) ({bsize}) in total, including earlier files. Please check before emptying.',
      exit_btn_open_bin: 'Open Recycle Bin',
      exit_btn_empty: 'Empty Bin & Exit',

      loading: 'Loading...',
      err_request: 'Request failed. Please try again.',
      restored_orig_ok: 'Original Windows settings restored.',

      // Sub-tools
      stutter_score: 'Event Log Stability',
      stutter_events: 'Events Inspected',
      stutter_critical: 'Critical',
      stutter_warnings: 'Warnings',
      stutter_none: 'No crash or freeze events found in this time window.',
      stutter_cause: 'Cause',
      stutter_fix: 'Recommended Fix',
      stutter_btn_fix: 'Inspect & Fix',
      stutter_modal_fixes_title: '1-Click Fix Options',
      stutter_modal_apply: 'Apply Selected Fixes',
      stutter_modal_applied: 'Applied ✓',
      stutter_resolved_badge: 'Resolved ✓',
      stutter_tab_active: 'Active Issues ({n})',
      stutter_tab_resolved: 'Resolved ({n})',
      stutter_all_resolved: 'All detected issues have been resolved ✓',
      stutter_verdict_crit: '{n} critical issue(s) remaining',
      stutter_verdict_warn: '{n} warning(s) remaining',
      stutter_resolved_empty: 'No resolved issues yet.',
      stutter_btn_reopen: 'Move Back to Active',
      stutter_resolved_at: 'Resolved: {ts}',
      stutter_modal_running: 'Applying...',
      stutter_modal_raw_log: 'Show raw Windows event log ({n})',
      stutter_modal_done: 'Completed {n} fix action(s).',
      stutter_sev_crit: 'Critical',
      stutter_sev_warn: 'Warning',
      stutter_sev_info: 'Info',
      stutter_24h: '24h',
      stutter_72h: '72h',
      stutter_7d: '7d',
      startup_search_ph: 'Search startup apps or tasks...',
      startup_all: 'All',
      startup_apps: 'Startup',
      startup_tasks: 'Scheduled Tasks',
      startup_high: 'High Impact',
      startup_disabled: 'Disabled',
      startup_protected: 'System Protected',
      startup_boot_title: 'Estimated Boot Time Impact',
      startup_before: 'Before Optimization',
      startup_after: 'Current Estimate',
      startup_saved: 'Saved: {sec} s ({pct}% faster)',
      startup_potential: 'Up to {sec} s more can be saved by disabling high-impact items.',
      startup_locked: 'System Protected',
      startup_uac_disable: 'Disable (UAC)',
      startup_uac_enable: 'Enable (UAC)',
      startup_details_tip: 'View details',
      thermal_cpu: 'Processor (CPU)',
      thermal_gpu: 'Graphics (GPU)',
      thermal_mobo: 'Motherboard',
      thermal_live: 'Live Sensor',
      thermal_est: 'Estimated',
      thermal_cooling_title: 'Windows Cooling Policy (SYSCOOLPOL)',
      thermal_cooling_sub: 'Motherboard fan curves stay under BIOS control. Performance modes do not change your fans.',
      thermal_active: 'Active (Default)',
      thermal_passive: 'Passive (Quiet)',
      drv_title: 'Device Drivers',
      drv_open_official: 'Official Site',
      drv_check_updates: 'Check Updates',
      drv_checking: 'Querying Windows Update…',
      drv_stat_outdated: 'Outdated / Update',
      drv_stat_check: 'Worth Checking',
      drv_stat_ok: 'Up to Date',
      drv_current_lbl: 'Installed',
      drv_latest_lbl: 'Latest (Windows Update)',
      drv_latest_unchecked: 'Not checked yet',
      drv_latest_uptodate: 'Up to date in Windows Update',
      drv_update_avail: 'Update Available',
      drv_wu_disclaimer: 'Windows Update is queried only when you click Check Updates. Day-1 GPU drivers may appear on the vendor site earlier.',
      drv_copy_ver: 'Copy',
      drv_copied: 'Copied: {v}',
      drv_checked_at: 'Checked at {ts} ({n} update(s))',
      drv_verify_vendor: 'Verify on vendor site',
      sys_title: 'Windows System Integrity',
      sys_run_sfc: 'Run Read-Only SFC Check (UAC)',
      bloat_title: 'Background Load & Services',
      bloat_services: 'Running Services',
      bloat_defender: 'Windows Defender',
      bloat_on: 'Active',
      bloat_off: 'Off',
      opt_title: 'System Tweaks',
      opt_apply_all: 'Apply All Recommended',
      opt_optimal: 'Optimal',
      opt_preview: 'Preview',
      disk_drives: 'Drives',
      disk_smart: 'SSD / Disk Health (S.M.A.R.T.)',
      disk_heavy: 'Large System Consumers',
      disk_map: 'Folder Space Map',
      disk_up: 'Up One Level',
      specs_cpu: 'Processor',
      specs_ram: 'Installed RAM',
      specs_gpu: 'Graphics Card',
      specs_mobo: 'Motherboard',
      specs_bios: 'BIOS',
      specs_os: 'Operating System',
      specs_sub: 'Hardware components & platform overview',
      specs_copy_btn: 'Copy Specs',
      specs_copied: 'Hardware specs copied to clipboard.',
      specs_top_ram: 'Top Memory Processes',
      free_gb_unit: '{free} GB free / {total} GB',
      proc_count_unit: '{n} processes • {mb} MB',
      redacted_count: '{n} redacted',
      prof_gaming: 'Gaming',
      prof_balanced: 'Balanced',
      prof_work: 'Work',
      anom_captured_title: 'Captured at the Moment of Spike',
      anom_live_cpu_title: 'Live Top CPU Processes Right Now',
      anom_live_ram_title: 'Live Top Memory Processes Right Now',
      anom_solutions_title: 'Recommended Actions',
      anom_cpu_tip_1: 'Use EcoQoS below to lower background helper/browser CPU priority without closing your apps (100% reversible).',
      anom_cpu_tip_2: 'If a game, compiler, antivirus scan (MsMpEng.exe), or Windows Update is running, short 100% spikes are normal.',
      anom_cpu_tip_3: 'Check Startup Apps or Background Load to disable heavy apps you do not need running in the background.',
      anom_ram_tip_1: 'Close unused browser tabs or heavy background apps shown above.',
      anom_ram_tip_2: 'Apply Recommended Fixes to safely trim standby/background memory.',
      anom_btn_ecoqos: 'Throttle Background (EcoQoS)',
      anom_btn_bloat: 'Open Background Load',
      anom_btn_stutter: 'Open Error Center',
      anom_btn_fixes: 'Open Recommended Fixes',
      anom_no_culprits: 'Spike ended quickly — live process list is shown below.',
      anom_ecoqos_done: 'Background processes throttled safely via EcoQoS.',
      anom_diag_title: "Diagnosis & Fix",
      anom_cooldown_note: "Auto-muted for {min} min so this alert won't repeat.",
      anom_tag_protected: "Protected",
      anom_tag_throttled: "Throttled ✓",
      anom_btn_throttle: "Throttle",
      anom_btn_throttle_proc: "Throttle {name} (EcoQoS)",
      anom_btn_lighten_bg: "Ease Background ({app} Protected)",
      anom_btn_trim_ram: "Free Background RAM",
      anom_btn_revert_eco: "Revert EcoQoS",
      anom_btn_snooze: "Mute 1h",
      anom_btn_startup: "Startup Apps",
      anom_snoozed_toast: "Muted alerts for {target} for {min} min.",
      anom_fix_throttled_ok: "{name} ({n} process) moved to Efficiency Mode — 1-click reversible.",
      anom_fix_throttled_fail: "{name} is no longer running or requires Administrator rights.",
      anom_fix_protected: "{name} is a protected game or system process and cannot be throttled.",
      anom_fix_bg_none: "No extra background helper processes needed throttling.",
      anom_fix_ram_ok: "Trimmed {n} background process(es) (~{mb} MB RAM released).",
      anom_fix_ram_none: "No idle background processes needed memory trimming.",
      anom_fix_reverted: "EcoQoS reverted — {n} process(es) restored to normal priority.",
      anom_d_game_bg_why: "{bg} ({bgPct}%) is using heavy CPU in the background while you play {app}. This is the likely cause of stutter.",
      anom_d_game_bg_s1: "Throttle {bg} with EcoQoS below — {app} stays completely untouched.",
      anom_d_game_bg_s2: "Close unused tabs, overlays, or background downloads inside {bg} while playing.",
      anom_d_game_why: "Your active game {app} ({pct}%) is using the CPU itself. This is normal, and no heavy background culprit was found.",
      anom_d_game_s1: "{app} is protected and will not be throttled. You can still ease minor background apps below for steadier FPS.",
      anom_d_game_s2: "If it stutters, cap FPS in-game (e.g. fps_max) or lower CPU-heavy settings like shadows and particles.",
      anom_d_heavy_why: "{app} ({pct}%) is running a heavy workload (rendering, compiling, or encoding). High CPU is normal until it finishes.",
      anom_d_heavy_s1: "Ease background apps below to keep the system responsive while {app} finishes.",
      anom_d_defender_why: "Windows Defender ({app}) is running a security scan ({pct}%). Windows protects it from external throttling.",
      anom_d_defender_s1: "It usually finishes in 2–5 minutes. To avoid scans during matches, add your game folder to Windows Security exclusions.",
      anom_d_update_why: "Windows Update ({app}) is installing or finalizing updates in the background ({pct}%).",
      anom_d_update_s1: "Let it finish and restart your PC when convenient — avoid force-closing update services.",
      anom_d_search_why: "Windows Search ({app}) is indexing files on disk ({pct}%).",
      anom_d_search_s1: "Indexing settles automatically within a few minutes; let it finish or pause Windows Search in Services if it keeps spiking.",
      anom_d_browser_why: "Browser {app} ({pct}%) is using heavy CPU — usually a video stream, heavy tab, or extension.",
      anom_d_browser_s1: "Throttle {app} below with EcoQoS (keeps all open tabs intact, 1-click reversible).",
      anom_d_browser_s2: "Pause background videos or close idle tabs while gaming.",
      anom_d_launcher_why: "Game launcher / overlay {app} ({pct}%) is active in the background (store page, update, or overlay).",
      anom_d_launcher_s1: "Throttle {app} below with EcoQoS — your game keeps running normally.",
      anom_d_launcher_s2: "Pause background downloads or disable the in-game overlay if stutter continues.",
      anom_d_cloud_why: "Cloud sync {app} ({pct}%) is uploading or indexing files in the background.",
      anom_d_cloud_s1: "Throttle {app} below or pause syncing temporarily while gaming.",
      anom_d_voice_why: "Voice / streaming app {app} ({pct}%) is using noticeable CPU (screen share, recording, or noise filter).",
      anom_d_voice_s1: "{app} is protected so your audio/stream won't cut out. Disable unused screen share or overlay if needed.",
      anom_d_sys_why: "Core Windows process {app} ({pct}%) is handling drivers, audio, or system maintenance. It is protected by Windows.",
      anom_d_sys_s1: "Open Error Center to check for repeating driver/service errors, or restart if uptime is very long.",
      anom_d_app_why: "{app} ({pct}%) is the main process causing high CPU load right now.",
      anom_d_app_s1: "Throttle {app} below with EcoQoS without closing it — 1-click reversible.",
      anom_d_app_s2: "If you don't need {app} running automatically, disable it in Startup Apps.",
      anom_d_ram_why: "{app} is the largest memory consumer ({mb} MB), pushing RAM usage to {pct}%.",
      anom_d_ram_s1: "Free idle background RAM below without closing your open apps.",
      anom_d_ram_s2: "Close unused browser tabs or heavy apps if RAM stays above 85%.",
      anom_d_clean_why: "The spike has already subsided — no single process is currently saturating the CPU.",
      anom_d_clean_s1: "Ease background apps below preemptively or open Error Center for driver/service logs.",
    },
    tr: {
      btn_scan: 'Sistemi Tara',
      btn_scanning: 'Taranıyor...',
      btn_close: 'Kapat',
      btn_cancel: 'İptal',
      btn_done: 'Tamam',
      btn_refresh: 'Yenile',
      btn_apply: 'Uygula',
      btn_apply_selected: 'Seçilenleri Uygula',
      btn_approve_fix: 'Düzeltmeyi Uygula',
      btn_inspect: "İncele ve Çöz",
      btn_fix: 'Düzelt',
      btn_go_section: 'İlgili bölüme git',
      btn_review_apply: 'İncele ve Uygula',
      btn_active_reconfig: 'Aktif — Düzenle',
      btn_restore_original: 'Orijinale Dön',
      btn_restore: 'Geri Yükle',
      btn_delete: 'Sil',
      btn_purge: 'Yedeği Sil',
      btn_open_folder: 'Klasörü Aç',
      btn_copy: 'Kopyala',
      btn_save_desktop: 'Masaüstüne Kaydet',
      btn_export: 'Dışa Aktar',
      btn_check: 'Kontrol Et',
      btn_enable: 'Etkinleştir',
      btn_disable: 'Devre Dışı Bırak',
      btn_yes: 'Evet',
      btn_no: 'Hayır',

      kpi_cpu: 'İşlemci (CPU)',
      kpi_ram: 'Bellek (RAM)',
      kpi_disk: 'C: Boş Alan',
      kpi_health: 'Sistem Sağlığı',
      kpi_live: 'Anlık',
      kpi_in_use: 'Kullanımda',
      kpi_system_drive: 'Sistem diski',
      status_scanning: 'Taranıyor...',
      scan_done_toast: 'Sistem taraması tamamlandı — Sağlık Puanı: {score}/100',
      scan_c_starting: 'C: sürücüsü, önbellekler ve SSD sağlığı taranıyor...',
      scan_c_done_toast: 'C: taraması tamamlandı — {n} öğe güncellendi.',
      status_good: 'Sağlıklı',
      status_fair: 'İyileştirilebilir',
      status_poor: 'Müdahale önerilir',
      issues_found: '{n} öneri hazır',
      no_issues: 'Acil sorun yok',

      modes_title: 'Performans Modları',
      modes_sub: 'Kullandığınız uygulamalara göre sistem kaynaklarını otomatik dengeler veya dilediğiniz profili tek tıkla seçebilirsiniz.',
      sf_title: 'Akıllı Optimizasyon',
      sf_pill_on: 'Akıllı Optimizasyon: Açık',
      sf_pill_off: 'Akıllı Optimizasyon: Kapalı',
      sf_sub: 'Aktif olarak kullandığınız uygulama ve oyunların anlık kaynak ihtiyacına göre sistemi otomatik optimize eder; işiniz bittiğinde tüm ayarları sessizce eski haline döndürür.',
      sf_watching: 'İzleniyor',
      sf_active_app: 'Odakta: {app}',
      sf_off_badge: 'Kapalı',
      sf_configure: 'Ayarla',
      sf_revert_now: 'Şimdi Geri Al',
      sf_modal_title: 'Akıllı Optimizasyon',
      sf_modal_sub: 'Çalışma yüküne duyarlı gerçek zamanlı kaynak odaklama ve otomatik geri dönüş',
      sf_safety_note: 'Güç Planı, voltaj ve BIOS fan eğrileri asla değiştirilmez. Oyun süreçlerine dokunulmaz (Anti-Cheat güvenli).',
      sf_mode_label: 'Tetikleme Davranışı',
      sf_mode_sub: 'Algılandığında otomatik uygula veya önce öner.',
      sf_mode_auto: 'Otomatik Uygula (Önerilen)',
      sf_mode_suggest: 'Sadece Öner',
      sf_autorevert_title: 'Çıkışta Otomatik Geri Dön',
      sf_autorevert_sub: 'Uygulama kapandıktan 12 sn sonra masaüstü efektleri ve öncelikleri normale döndürür.',
      sf_custom_title: 'Özel Takip Edilecek Uygulamalar (.exe)',
      sf_custom_sub: 'Oyunlar ve yüksek kaynak gerektiren uygulamalar otomatik tanınır. Dilerseniz önceliklendirmek istediğiniz ek uygulama (.exe) adlarını aşağıdan ekleyebilirsiniz:',
      sf_custom_add: 'Ekle',
      sf_saved_toast: 'Akıllı Optimizasyon güncellendi.',
      mode_active_pill: 'Aktif: {name}',
      home_issues_title: 'Sistem Tarama Özeti',
      home_tools_title: 'Öne Çıkanlar ve Hızlı Araçlar',
      badge_featured: 'Öne Çıkan',
      hero_dns_title: 'Akıllı DNS ve Ping Testi',
      hero_stutter_title: 'Hata ve Kasma Merkezi',
      btn_review_all: 'Tümünü İncele',
      all_clear_msg: 'Taranan 6 alanda acil sorun bulunmadı — sistem sağlıklı.',
      scan_pill_running: 'Taranıyor %{pct}',
      scan_pill_fixes: '6 alan tarandı • {n} düzeltilebilir',
      scan_pill_clean: '6 alan tarandı • Temiz ✓',
      scan_live_intro: 'Sisteminiz 6 alanda taranıyor — temizlenebilir ve düzeltilebilir öğeler belirleniyor:',
      scan_step_metrics: 'CPU, RAM ve Disk Durumu',
      scan_step_junk: 'Geçici Dosya & Önbellekler',
      scan_step_dl: 'Eski İndirilenler & Kurulumlar',
      scan_step_dups: 'Disk & SSD Alanı',
      scan_step_security: 'Windows Güvenliği',
      scan_step_startup: 'Başlangıç Uygulamaları',
      scan_step_bg: 'Arka Plan Servisleri & Güvenlik',
      scan_st_done: 'Tarandı ✓',
      scan_st_active: 'Taranıyor...',
      scan_st_wait: 'Sırada',
      scan_audit_clean: 'Temiz ✓',
      scan_audit_none: 'Yok ✓',
      scan_audit_apps: '{n} uygulama',
      scan_audit_svcs: '{n} servis',
      scan_audit_def_on: 'Defender Aktif',
      scan_audit_def_off: 'Defender Kapalı',
      scan_fixable_heading: 'Düzeltilebilecek Bulgular ({n})',
      qt_storage_sub: 'Geçici ve önbellek',
      qt_dns_sub: 'En hızlı DNS ve düşük ping',
      qt_startup_sub: 'Açılış hızı yönetimi',
      qt_errors_sub: 'Kasma ve çökme nedenlerini bul',

      nav_home: 'Özet',
      nav_cleanup: 'Depolama',
      nav_dns: 'Akıllı DNS',
      nav_errors: 'Hata Merkezi',
      nav_backups: 'Yedekler',
      nav_tools: 'Uygulamalar',
      nav_system: 'Sistem',

      dns_title: 'Akıllı DNS ve Ağ',
      dns_sub: 'DNS alan adı çözümleme hızını (ilk bağlantı tepkisi) ölçer ve otomatik yedek alarak uygular.',
      btn_dns_flush: 'DNS Temizle',
      btn_dns_bench: 'DNS Hızını Ölç',
      dns_list_title: 'DNS Sağlayıcıları',
      dns_ready_pill: 'Hazır',
      dns_testing: 'Ölçülüyor...',
      dns_loading_title: 'DNS adresleri listeleniyor ve ağ durumu kontrol ediliyor...',
      dns_loading_sub: 'Aktif ağ bağdaştırıcınız algılanıyor ve gecikme testleri hazırlanıyor.',
      dns_safe_note: 'Her değişiklikten önce mevcut DNS ayarlarınız yedeklenir.',
      btn_dns_revert_snap: 'Önceki DNS Ayarına Dön',
      btn_dns_revert_auto: 'Otomatiğe Sıfırla (DHCP)',
      dns_adapter: 'Aktif Bağdaştırıcı',
      dns_current: 'Mevcut DNS',
      dns_mode: 'Yapılandırma',
      dns_dhcp: 'Otomatik (DHCP)',
      dns_static: 'Özel DNS',
      dns_fastest_pick: 'Hattınız için en hızlı DNS: {name} ({ms} ms)',
      dns_apply_fastest: 'En Hızlıyı Uygula',
      dns_active_tag: 'Aktif',
      dns_btn_active: 'Aktif ✓',
      dns_rank_best: 'En Hızlı',
      dns_qual_excellent: 'Mükemmel',
      dns_qual_good: 'İyi',
      dns_qual_moderate: 'Orta',
      dns_qual_slow: 'Yavaş',
      dns_qual_unreach: 'Erişilemedi',
      dns_qual_measuring: 'Ölçülüyor...',

      netq_title: 'Bağlantı Kalitesi ve Düşük Gecikme Modu',
      netq_sub: 'DNS’ten bağımsızdır — gerçek ICMP ping, jitter, bufferbloat ölçer ve Windows TCP/IP paket akışını hızlandırır.',
      netq_ready_pill: 'Hazır',
      btn_netq_test: 'Kalite Testini Başlat',
      netq_servers_title: 'Ping Süresine Göre Sunucular',
      netq_tcp_title: 'Windows TCP/IP Düşük Gecikme Modu',
      btn_netq_apply: 'Düşük Gecikmeyi Uygula',
      btn_netq_revert: 'Varsayılana Dön',
      netq_optimized: 'Düşük Gecikme Aktif',
      netq_standard: 'Windows Varsayılanı',
      netq_ping: 'Ortalama Ping',
      netq_jitter: 'Jitter (Dalgalanma)',
      netq_loss: 'Paket Kaybı',
      netq_bloat: 'Bufferbloat',
      netq_no_test: 'Ping, jitter ve paket kaybını ölçmek için "Kalite Testini Başlat" butonuna tıklayın.',

      cleanup_title: 'Depolama ve Temizlik',
      cleanup_sub: 'C: sürücüsündeki geçici ve tarayıcı önbelleklerini yedekli temizleyin. Belgelerinize dokunulmaz.',
      btn_sel_all: 'Tümünü Seç',
      btn_sel_none: 'Seçimi Temizle',
      btn_undo_last: 'Son Temizliği Geri Al',
      btn_scan_c: 'C: Yeniden Tara',
      tab_cookies: 'Önbellek ve Geçici',
      tab_storage: 'Disk ve SSD Sağlığı',
      tab_dups: 'Çift Dosyalar',
      tab_downloads: 'Eski İndirilenler',
      tab_devdisks: 'Geliştirici Önbellekleri',
      cleanup_safe_note: 'Temizlenen dosyalar önce yedeklenir ve istendiğinde geri yüklenebilir.',
      btn_undo: 'Geri Al',
      btn_clean_now: 'Seçilenleri Temizle',
      btn_cleaning: 'Temizleniyor...',
      recycled_summary: '{n} dosya ({size}) Geri Dönüşüm Kutusu\'na taşındı.',
      recycled_none: 'Seçili dosyalar kullanımda olduğu veya zaten silindiği için taşınamadı.',
      dup_safe_note: 'Seçilen kopyalar kalıcı silinmez, Windows Geri Dönüşüm Kutusu\'na taşınır.',
      btn_recycle_dups: 'Geri Dönüşüme Taşı',
      btn_dl_select_rec: 'Önerilenleri Seç',
      dl_safe_note: 'Seçilen dosyalar güvenle Windows Geri Dönüşüm Kutusu\'na taşınır.',
      devdisks_title: 'Geliştirici ve Yerel Model Önbellekleri (Salt Okunur)',
      devdisks_sub: 'Ollama, HuggingFace, WSL2, npm ve Docker disk kullanımını inceleyin.',
      selected_summary: '{n} öğe seçili ({size})',
      nothing_selected: 'Öğe seçilmedi',
      empty_cleanup: 'Şu anda temizlenecek geçici önbellek bulunamadı.',
      empty_dups: 'C: sürücüsünde çift dosya bulunamadı.',
      empty_downloads: 'Seçilen sürede İndirilenler klasöründe açılmamış/unutulmuş dosya bulunamadı.',
      dl_filter_30: '30+ Gün Açılmayanlar',
      dl_filter_60: '60+ Gün',
      dl_filter_14: '14+ Gün',
      dl_filter_all: 'Tüm Dosyalar',
      dl_stats_summary: '{n} dosya • {size}',
      ctx_show_location: 'Dosya Konumunu Göster',
      ctx_copy_path: 'Dosya Yolunu Kopyala',
      ctx_path_copied: 'Dosya yolu panoya kopyalandı.',
      ctx_recycle_one: 'Geri Dönüşüm Kutusu\'na Taşı',
      empty_devdisks: 'Büyük geliştirici önbelleği tespit edilmedi.',
      cookie_warn_tag: 'Oturumları kapatır',
      protected_tag: 'Korumalı',

      backup_title: 'Yedekler ve Geri Yükleme',
      backup_sub: 'Her ayar değişikliği ve temizlik otomatik olarak geri yükleme noktası oluşturur.',
      btn_manual_snap: 'Yedek Oluştur',
      btn_recycle_bin: 'Geri Dönüşüm Kutusu',
      value_ledger_title: 'İşlem Özeti',
      val_freed: 'Açılan Alan',
      val_modes: 'Uygulanan Modlar',
      val_startup: 'Başlangıç Ayarları',
      val_snaps: 'Toplam Yedek',
      snap_list_title: 'Ayar Yedekleri',
      undo_list_title: 'Temizlenen Dosya Yedekleri',
      empty_snaps: 'Henüz ayar yedeği yok.',
      empty_vault: 'Henüz dosya temizlik yedeği yok.',
      reverted_tag: 'Geri Yüklendi',
      purged_tag: 'Silindi',

      tool_stutter: 'Hata Merkezi',
      tool_startup: 'Başlangıç Uygulamaları',
      tool_uninstaller: 'Uygulama Kaldırıcı',
      tool_specs: 'Donanım',
      tool_thermal: 'Sıcaklıklar',
      tool_drv: 'Sürücüler',
      tool_sys: 'Sistem Bütünlüğü',
      tool_bloat: 'Arka Plan Yükü',
      tool_opt: 'İnce Ayarlar',

      uninst_title: 'Uygulama Kaldırıcı',
      uninst_sub: 'Uygulamaları kaldırın, kalan dosya ve kayıt defteri artıklarını temizleyin veya bozuk girişleri zorla silin.',
      uninst_desktop: 'Masaüstü',
      uninst_store: 'Microsoft Store',
      uninst_search_ph: 'Aranacak programı yazın...',
      uninst_col_name: 'Program Adı',
      uninst_col_size: 'Boyut',
      uninst_col_date: 'Kurulum Tarihi',
      uninst_footer_total: '{n} programın toplam boyutu {size}',
      uninst_footer_hint: 'Sağ tık: Eylemler • Çift tık: Kaldır',
      uninst_empty: 'Eşleşen yüklü uygulama bulunamadı.',
      uninst_btn_uninstall: 'Kaldır',
      uninst_btn_force: 'Zorla Kaldır',
      uninst_btn_scan_lo: 'Kalıntı Tara',
      uninst_btn_folder: 'Kurulum Klasörü',
      uninst_btn_copy_reg: 'Kayıt Defteri Yolunu Kopyala',
      uninst_reg_copied: 'Kayıt defteri yolu panoya kopyalandı.',
      uninst_protected_badge: 'Sistem / Sürücü',
      uninst_launching: '"{name}" kaldırıcısı başlatıldı — tamamlanması bekleniyor...',
      uninst_scanning_force: '"{name}" için kurulum klasörü, AppData ve kayıt defteri taranıyor...',
      uninst_modal_post: 'Kalıntı Taraması — {name}',
      uninst_modal_force: 'Zorla Kaldır — {name}',
      uninst_perm_notice: 'Kalıcı silme: Seçilen klasör, dosya ve kayıt defteri anahtarları Geri Dönüşüm Kutusu\'na gönderilmeden doğrudan silinir.',
      uninst_kill_procs: 'Uygulama klasöründeki çalışan süreçleri kapat: {procs}',
      uninst_rescan: 'Kalıntıları Yeniden Tara',
      uninst_purge_btn: 'Seçilenleri Kalıcı Sil',
      uninst_purging: 'Kalıcı olarak siliniyor...',
      uninst_no_leftovers: 'Dosya veya kayıt defteri kalıntısı bulunamadı — sistem tertemiz!',
      uninst_sel_summary: '{n} seçili ({fs} dosya/klasör, {reg} kayıt defteri)',
      uninst_none_selected: 'Silmek için en az bir kalıntı seçin.',
      uninst_kind_folder: 'Klasör',
      uninst_kind_file: 'Dosya',
      uninst_kind_reg: 'Kayıt Defteri',

      fix_modal_title: 'İncele ve Düzelt',
      dryrun_title: 'Mod Değişikliklerini Onayla',
      dryrun_sub: 'Uygulanacak ayarları seçin. İşaretli olmayan ayarlara DOKUNULMAZ.',
      dryrun_optin_badge: 'İsteğe Bağlı (Kapalı)',
      dryrun_optimal_badge: 'Zaten uygun',
      dryrun_will_change: 'Güncellenecek',
      dryrun_meta_orig: 'Orijinal Windows ayarlarınız otomatik kaydedilir. İstediğiniz zaman "Orijinale Dön" ile geri alabilirsiniz.',
      dryrun_none_selected: 'Uygulamak için en az bir seçenek işaretleyin.',
      dryrun_select_all: 'Tümünü Seç',
      dryrun_select_safe: 'Sadece Önerilenler',
      dryrun_saved_note: 'Bu mod için son seçiminiz hatırlandı.',

      explain_what: 'Bu nedir?',
      explain_impact: 'Değiştirilirse ne olur?',
      explain_undo: 'Geri alınabilir mi?',

      diag_title: 'Tanılama Raporu',
      diag_sub: 'Gizlilik korumalı özet (kullanıcı adı, IP ve SID kaldırılmıştır).',
      diag_copied: 'Panoya kopyalandı.',

      settings_title: 'Ayarlar',
      settings_sub: 'Görünüm, dil, başlangıç davranışı ve güncellemeler',
      set_theme_title: 'Görünüm',
      set_theme_sub: 'Koyu Zümrüt (varsayılan), Kırık Krem Açık veya Windows temasını seçin.',
      set_lang_title: 'Dil',
      set_lang_sub: 'Windows sistem dilini otomatik algılar veya elle seçebilirsiniz.',
      lang_auto: 'Otomatik (Windows)',
      theme_light: 'Açık',
      theme_dark: 'Koyu',
      theme_system: 'Sistem',
      set_guard_title: 'Canlı Anomali Uyarıları',
      set_guard_sub: 'CPU, RAM veya sıcaklık beklenmedik şekilde yükselirse uyar.',
      guard_on: 'Açık',
      guard_off: 'Kapalı',
      set_autostart_title: 'Windows ile Başlat (Arka Planda)',
      set_autostart_sub: 'Oturum açıldığında bildirim alanında (gizli simgelerde) simge durumunda başlat.',
      autostart_on: 'Açık',
      autostart_off: 'Kapalı',
      ecoqos_title: 'EcoQoS Arka Plan Kısıtlama',
      ecoqos_sub: 'Oyun ve Çalışma modlarında boşta bekleyen yardımcı işlemlerin CPU önceliğini düşürür.',
      set_update_title: 'Güncelleme Kontrolü (GitHub)',
      set_update_sub: 'Yeni sürümleri kontrol etmek için isteğe bağlı depo (sahip/depo).',
      set_diag_title: 'Tanılama Raporu',
      set_diag_sub: 'Gizliliği temizlenmiş sistem özeti dışa aktar.',

      exit_title: 'Core Optimizer Kapatılsın mı?',
      exit_desc: 'Uygulamadan çıkmak istediğinize emin misiniz?',
      exit_recycle_note: 'Bu oturumda temizlediğiniz {n} öğe ({size}) güvenliğiniz için Geri Dönüşüm Kutusu’na taşındı. İsterseniz önce kontrol edin; diskte gerçek yer açılması için çıkmadan önce oradan da temizleyebilirim.',
      exit_recycle_extra: 'Geri Dönüşüm Kutusu’nda önceki dosyalarınızla birlikte toplam {bn} öğe ({bsize}) bulunuyor. Boşaltmadan önce kontrol etmenizi öneririz.',
      exit_btn_open_bin: 'Geri Dönüşüm Kutusunu Aç',
      exit_btn_empty: 'Boşalt ve Çık',

      loading: 'Yükleniyor...',
      err_request: 'İşlem başarısız oldu. Lütfen tekrar deneyin.',
      restored_orig_ok: 'Orijinal Windows ayarları geri yüklendi.',

      // Sub-tools
      stutter_score: 'Olay Günlüğü Kararlılığı',
      stutter_events: 'İncelenen Olay',
      stutter_critical: 'Kritik',
      stutter_warnings: 'Uyarı',
      stutter_none: 'Bu zaman aralığında çökme veya donma olayı bulunamadı.',
      stutter_cause: 'Neden',
      stutter_fix: 'Önerilen Çözüm',
      stutter_btn_fix: 'İncele ve Çöz',
      stutter_modal_fixes_title: 'Tek Tıkla Çözüm Seçenekleri',
      stutter_modal_apply: 'Seçili Çözümleri Uygula',
      stutter_modal_applied: 'Uygulandı ✓',
      stutter_resolved_badge: 'Çözüldü ✓',
      stutter_tab_active: 'Aktif Sorunlar ({n})',
      stutter_tab_resolved: 'Çözülenler ({n})',
      stutter_all_resolved: 'Tespit edilen tüm sorunlar çözüldü ✓',
      stutter_verdict_crit: '{n} kritik sorun kaldı',
      stutter_verdict_warn: '{n} uyarı kaldı',
      stutter_resolved_empty: 'Henüz çözülen bir sorun yok.',
      stutter_btn_reopen: 'Aktife Geri Al',
      stutter_resolved_at: 'Çözülme: {ts}',
      stutter_modal_running: 'Uygulanıyor...',
      stutter_modal_raw_log: 'Ham Windows olay kaydını göster ({n})',
      stutter_modal_done: '{n} çözüm adımı tamamlandı.',
      stutter_sev_crit: 'Kritik',
      stutter_sev_warn: 'Uyarı',
      stutter_sev_info: 'Bilgi',
      stutter_24h: '24s',
      stutter_72h: '72s',
      stutter_7d: '7g',
      startup_search_ph: 'Başlangıç uygulaması veya görev ara...',
      startup_all: 'Tümü',
      startup_apps: 'Başlangıç',
      startup_tasks: 'Zamanlanmış Görevler',
      startup_high: 'Yüksek Etki',
      startup_disabled: 'Devre Dışı',
      startup_protected: 'Sistem Korumalı',
      startup_boot_title: 'Tahmini Açılış Süresi Etkisi',
      startup_before: 'Optimizasyon Öncesi',
      startup_after: 'Güncel Tahmin',
      startup_saved: 'Kazanılan: {sec} sn (%{pct} daha hızlı)',
      startup_potential: 'Yüksek etkili öğeleri kapatarak {sec} sn daha kazanabilirsiniz.',
      startup_locked: 'Sistem Korumalı',
      startup_uac_disable: 'Devre Dışı Bırak (UAC)',
      startup_uac_enable: 'Etkinleştir (UAC)',
      startup_details_tip: 'Detayları gör',
      thermal_cpu: 'İşlemci (CPU)',
      thermal_gpu: 'Ekran Kartı (GPU)',
      thermal_mobo: 'Anakart',
      thermal_live: 'Canlı Sensör',
      thermal_est: 'Tahmini',
      thermal_cooling_title: 'Windows Soğutma İlkesi (SYSCOOLPOL)',
      thermal_cooling_sub: 'Anakart fan eğrileri BIOS kontrolünde kalır. Performans modları fanlarınızı değiştirmez.',
      thermal_active: 'Aktif (Varsayılan)',
      thermal_passive: 'Pasif (Sessiz)',
      drv_title: 'Donanım Sürücüleri',
      drv_open_official: 'Resmi Sayfa',
      drv_check_updates: 'Güncellemeleri Denetle',
      drv_checking: 'Windows Update sorgulanıyor…',
      drv_stat_outdated: 'Eski / Güncelleme',
      drv_stat_check: 'Kontrol Önerilir',
      drv_stat_ok: 'Güncel',
      drv_current_lbl: 'Mevcut Sürüm',
      drv_latest_lbl: 'En Güncel (Windows Update)',
      drv_latest_unchecked: 'Henüz denetlenmedi',
      drv_latest_uptodate: 'Windows Update’te güncel',
      drv_update_avail: 'Güncelleme Var',
      drv_wu_disclaimer: 'Windows Update yalnızca Güncellemeleri Denetle’ye bastığınızda sorgulanır. 1. gün GPU sürücüleri üretici sitesine daha erken düşebilir.',
      drv_copy_ver: 'Kopyala',
      drv_copied: 'Kopyalandı: {v}',
      drv_checked_at: '{ts} kontrol edildi ({n} güncelleme)',
      drv_verify_vendor: 'Resmi sayfadan doğrulayın',
      sys_title: 'Windows Sistem Bütünlüğü',
      sys_run_sfc: 'Salt-Okunur SFC Kontrolü Başlat (UAC)',
      bloat_title: 'Arka Plan Yükü ve Servisler',
      bloat_services: 'Çalışan Servisler',
      bloat_defender: 'Windows Defender',
      bloat_on: 'Aktif',
      bloat_off: 'Kapalı',
      opt_title: 'Sistem İnce Ayarları',
      opt_apply_all: 'Önerilenlerin Tümünü Uygula',
      opt_optimal: 'Uygun',
      opt_preview: 'Önizle',
      disk_drives: 'Sürücüler',
      disk_smart: 'SSD / Disk Sağlığı (S.M.A.R.T.)',
      disk_heavy: 'Büyük Sistem Öğeleri',
      disk_map: 'Klasör Alan Haritası',
      disk_up: 'Üst Klasör',
      specs_cpu: 'İşlemci',
      specs_ram: 'Yüklü Bellek (RAM)',
      specs_gpu: 'Ekran Kartı',
      specs_mobo: 'Anakart',
      specs_bios: 'BIOS',
      specs_os: 'İşletim Sistemi',
      specs_sub: 'Sistem bileşenleri ve platform özeti',
      specs_copy_btn: 'Özellikleri Kopyala',
      specs_copied: 'Donanım özellikleri panoya kopyalandı.',
      specs_top_ram: 'En Çok Bellek Kullanan İşlemler',
      free_gb_unit: '{free} GB boş / {total} GB',
      proc_count_unit: '{n} işlem • {mb} MB',
      redacted_count: '{n} gizlendi',
      prof_gaming: 'Oyun',
      prof_balanced: 'Dengeli',
      prof_work: 'Çalışma',
      anom_captured_title: 'Sıçrama Anında Yakalanan İşlemler',
      anom_live_cpu_title: 'Şu An En Çok CPU Kullanan İşlemler',
      anom_live_ram_title: 'Şu An En Çok RAM Kullanan İşlemler',
      anom_solutions_title: 'Önerilen Çözüm Adımları',
      anom_cpu_tip_1: 'Aşağıdaki EcoQoS butonu ile uygulamalarınızı kapatmadan arka plan yardımcı/tarayıcı işlemlerinin CPU önceliğini güvenle düşürebilirsiniz (%100 geri alınabilir).',
      anom_cpu_tip_2: 'Oyun açılışı, derleme, Windows Defender taraması (MsMpEng.exe) veya güncelleme sırasında kısa süreli %100 sıçramalar normaldir.',
      anom_cpu_tip_3: 'Sürekli tekrarlıyorsa Başlangıç Uygulamaları veya Arka Plan Yükü sekmesinden gereksiz programları kapatın.',
      anom_ram_tip_1: 'Yukarıda en çok bellek kullanan tarayıcı sekmelerini veya kullanılmayan uygulamaları kapatın.',
      anom_ram_tip_2: 'Önerilen Düzeltmeler ile arka plan belleğini güvenle rahatlatın.',
      anom_btn_ecoqos: 'Arka Planı Kısıtla (EcoQoS)',
      anom_btn_bloat: 'Arka Plan Yükünü Aç',
      anom_btn_stutter: 'Hata Merkezini Aç',
      anom_btn_fixes: 'Önerilen Düzeltmeler',
      anom_no_culprits: 'Sıçrama hızlıca sona erdi — anlık işlem listesi aşağıda gösteriliyor.',
      anom_ecoqos_done: 'Arka plan işlemleri EcoQoS ile güvenle kısıtlandı.',
      anom_diag_title: "Teşhis ve Çözüm",
      anom_cooldown_note: "Sürekli rahatsız etmemesi için {min} dk boyunca otomatik susturuldu.",
      anom_tag_protected: "Korumalı",
      anom_tag_throttled: "Kısıtlandı ✓",
      anom_btn_throttle: "Kısıtla",
      anom_btn_throttle_proc: "{name} İşlemini Kısıtla",
      anom_btn_lighten_bg: "Arka Planı Hafiflet ({app} Korunur)",
      anom_btn_trim_ram: "Arka Plan RAM'i Rahatlat",
      anom_btn_revert_eco: "Geri Al",
      anom_btn_snooze: "1 Saat Sustur",
      anom_btn_startup: "Başlangıç Uygulamaları",
      anom_snoozed_toast: "{target} için uyarılar {min} dakika susturuldu.",
      anom_fix_throttled_ok: "{name} ({n} işlem) Verimlilik Moduna alındı — tek tıkla geri alınabilir.",
      anom_fix_throttled_fail: "{name} artık çalışmıyor veya yönetici izni gerektiriyor.",
      anom_fix_protected: "{name} korumalı bir oyun veya sistem işlemidir; güvenliğiniz için kısıtlanamaz.",
      anom_fix_bg_none: "Kısıtlanacak ek arka plan yardımcı süreci bulunmadı.",
      anom_fix_ram_ok: "{n} arka plan süreci sıkıştırıldı (~{mb} MB RAM serbest bırakıldı).",
      anom_fix_ram_none: "Sıkıştırılacak uygun arka plan süreci bulunmadı.",
      anom_fix_reverted: "EcoQoS geri alındı — {n} işlem normal önceliğine döndürüldü.",
      anom_d_game_bg_why: "{app} oynarken arka planda {bg} (%{bgPct}) yüksek CPU kullanıyor. Takılmanın en olası sebebi bu işlem.",
      anom_d_game_bg_s1: "Aşağıdan {bg} işlemini EcoQoS ile kısıtla — {app} hiç etkilenmez.",
      anom_d_game_bg_s2: "Oyun sırasında {bg} içindeki gereksiz sekmeleri, katmanları (overlay) veya indirmeleri duraklat.",
      anom_d_game_why: "İşlemci yükünü doğrudan aktif oyunun {app} (%{pct}) oluşturuyor. Bu normaldir; arka planda ağır başka bir uygulama yok.",
      anom_d_game_s1: "{app} korumalı olduğu için kısıtlanmaz. Daha stabil FPS için yine de aşağıdan arka plan uygulamalarını hafifletebilirsin.",
      anom_d_game_s2: "Takılma hissediyorsan oyun içinde FPS sınırı koy (örn. fps_max) veya gölge/parçacık ayarlarını düşür.",
      anom_d_heavy_why: "{app} (%{pct}) ağır bir iş yapıyor (render, derleme veya video işleme). İşlem bitene kadar yüksek CPU normaldir.",
      anom_d_heavy_s1: "{app} devam ederken sistemin akıcı kalması için aşağıdan arka plan uygulamalarını hafifletebilirsin.",
      anom_d_defender_why: "Windows Defender ({app}) arka planda tarama yapıyor (%{pct}). Windows bu işlemi dış kısıtlamaya karşı korur.",
      anom_d_defender_s1: "Genellikle 2–5 dakikada biter. Oyun sırasında tekrarlamaması için oyun klasörünü Windows Güvenliği dışlamalarına ekleyebilirsin.",
      anom_d_update_why: "Windows Update ({app}) arka planda güncelleme kuruyor veya tamamlıyor (%{pct}).",
      anom_d_update_s1: "Bitmesini bekle ve uygun olduğunda bilgisayarı yeniden başlat; güncelleme servisini zorla kapatma.",
      anom_d_search_why: "Windows Arama ({app}) diskteki dosyaları dizine ekliyor (%{pct}).",
      anom_d_search_s1: "Birkaç dakikada kendiliğinden sakinleşir; sürekli tekrarlıyorsa Hizmetler'den Windows Search dizinlemeyi duraklatabilirsin.",
      anom_d_browser_why: "Tarayıcı {app} (%{pct}) yüksek CPU tüketiyor — genellikle arka plandaki video, yoğun sekme veya eklentiden kaynaklanır.",
      anom_d_browser_s1: "Aşağıdan {app} tarayıcısını EcoQoS ile kısıtla (açık sekmelerin kapanmaz, tek tıkla geri alınır).",
      anom_d_browser_s2: "Oyun oynarken arka plandaki videoları duraklat veya kullanmadığın sekmeleri kapat.",
      anom_d_launcher_why: "Oyun başlatıcısı / arayüz {app} (%{pct}) arka planda aktif (mağaza sayfası, güncelleme veya overlay).",
      anom_d_launcher_s1: "Aşağıdan {app} işlemini EcoQoS ile kısıtla — oyunun normal şekilde çalışmaya devam eder.",
      anom_d_launcher_s2: "Takılma sürerse arka plan indirmelerini duraklat veya oyun içi katmanı (overlay) kapat.",
      anom_d_cloud_why: "Bulut eşitleme {app} (%{pct}) arka planda dosya yüklüyor veya tarıyor.",
      anom_d_cloud_s1: "Aşağıdan {app} işlemini kısıtla veya oyun süresince eşitlemeyi geçici olarak duraklat.",
      anom_d_voice_why: "Ses / yayın uygulaması {app} (%{pct}) belirgin CPU kullanıyor (ekran paylaşımı, kayıt veya gürültü engelleme).",
      anom_d_voice_s1: "Sesin veya yayının kesilmemesi için {app} korumalıdır. Gerekmiyorsa ekran paylaşımını veya overlay'i kapat.",
      anom_d_sys_why: "Çekirdek Windows işlemi {app} (%{pct}) sürücü, ses veya sistem bakımı yürütüyor. Windows tarafından korunur.",
      anom_d_sys_s1: "Tekrarlayan sürücü/servis hataları için Hata Merkezi'ni aç; bilgisayar uzun süredir açıksa yeniden başlat.",
      anom_d_app_why: "Şu an yüksek CPU yükünün ana kaynağı {app} (%{pct}) işlemi.",
      anom_d_app_s1: "Aşağıdan {app} işlemini kapatmadan Verimlilik Moduna (EcoQoS) al — tek tıkla geri alınabilir.",
      anom_d_app_s2: "{app} otomatik açılmasın istiyorsan Başlangıç Uygulamaları'ndan devre dışı bırak.",
      anom_d_ram_why: "En fazla belleği {app} ({mb} MB) kullanıyor; toplam RAM kullanımı %{pct} seviyesinde.",
      anom_d_ram_s1: "Aşağıdan açık uygulamalarını kapatmadan arka plan RAM'ini güvenle rahatlat.",
      anom_d_ram_s2: "RAM %85 üzerinde kalıyorsa kullanılmayan tarayıcı sekmelerini veya ağır uygulamaları kapat.",
      anom_d_clean_why: "Sıçrama zaten sona erdi — şu an işlemciyi tek başına zorlayan bir uygulama görünmüyor.",
      anom_d_clean_s1: "Önlem olarak aşağıdan arka plan uygulamalarını hafifletebilir veya Hata Merkezi'ni kontrol edebilirsin.",
    },
    fr: {
      btn_scan: 'Analyser le PC',
      btn_scanning: 'Analyse en cours...',
      btn_close: 'Fermer',
      btn_cancel: 'Annuler',
      btn_done: 'Terminé',
      btn_refresh: 'Actualiser',
      btn_apply: 'Appliquer',
      btn_apply_selected: 'Appliquer la sélection',
      btn_approve_fix: 'Appliquer le correctif',
      btn_inspect: "Examiner & réparer",
      btn_fix: 'Corriger',
      btn_go_section: 'Aller à la section',
      btn_review_apply: 'Vérifier et appliquer',
      btn_active_reconfig: 'Actif — Reconfigurer',
      btn_restore_original: 'Rétablir l’origine',
      btn_restore: 'Restaurer',
      btn_delete: 'Supprimer',
      btn_purge: 'Supprimer la sauvegarde',
      btn_open_folder: 'Ouvrir le dossier',
      btn_copy: 'Copier',
      btn_save_desktop: 'Enregistrer sur le Bureau',
      btn_export: 'Exporter',
      btn_check: 'Vérifier',
      btn_enable: 'Activer',
      btn_disable: 'Désactiver',
      btn_yes: 'Oui',
      btn_no: 'Non',

      kpi_cpu: 'Charge CPU',
      kpi_ram: 'Mémoire (RAM)',
      kpi_disk: 'Disque C: libre',
      kpi_health: 'Santé du système',
      kpi_live: 'En direct',
      kpi_in_use: 'Utilisée',
      kpi_system_drive: 'Disque système',
      status_scanning: 'Analyse en cours...',
      scan_done_toast: 'Analyse du système terminée — Score de santé : {score}/100',
      scan_c_starting: 'Analyse du disque C:, des caches et de l’état du SSD...',
      scan_c_done_toast: 'Nouvelle analyse de C: terminée — {n} élément(s) actualisé(s).',
      status_good: 'Sain',
      status_fair: 'Attention requise',
      status_poor: 'Action recommandée',
      issues_found: '{n} correctif(s) prêt(s)',
      no_issues: 'Aucun problème urgent',

      modes_title: 'Modes de performance',
      modes_sub: 'Équilibre automatiquement les ressources selon vos usages actifs, ou changez de profil manuellement à tout moment.',
      sf_title: 'Optimisation intelligente',
      sf_pill_on: 'Optimisation intelligente : Activée',
      sf_pill_off: 'Optimisation intelligente : Désactivée',
      sf_sub: 'Optimise dynamiquement les ressources système selon les besoins réels de vos applications et jeux actifs, puis rétablit tout automatiquement à la fermeture.',
      sf_watching: 'Surveillance',
      sf_active_app: 'Actif : {app}',
      sf_off_badge: 'Désactivé',
      sf_configure: 'Configurer',
      sf_revert_now: 'Rétablir maintenant',
      sf_modal_title: 'Optimisation intelligente',
      sf_modal_sub: 'Priorisation intelligente en temps réel avec retour automatique',
      sf_safety_note: 'Le plan d’alimentation, la tension et les courbes BIOS des ventilateurs ne sont jamais modifiés. Les jeux ne sont pas altérés (sûr Anti-Cheat).',
      sf_mode_label: 'Comportement',
      sf_mode_sub: 'Appliquer automatiquement dès détection ou proposer d’abord.',
      sf_mode_auto: 'Appliquer auto (recommandé)',
      sf_mode_suggest: 'Suggérer uniquement',
      sf_autorevert_title: 'Retour automatique à la fermeture',
      sf_autorevert_sub: 'Rétablit effets et priorités 12 s après la fermeture de l’application.',
      sf_custom_title: 'Applications personnalisées (.exe)',
      sf_custom_sub: 'Les jeux et applications exigeantes sont détectés automatiquement. Ajoutez si besoin des exécutables (.exe) personnalisés ci-dessous :',
      sf_custom_add: 'Ajouter',
      sf_saved_toast: 'Optimisation intelligente mise à jour.',
      mode_active_pill: 'Actif : {name}',
      home_issues_title: 'Résumé de l’analyse système',
      home_tools_title: 'Outils phares et accès rapide',
      badge_featured: 'En vedette',
      hero_dns_title: 'DNS intelligent et latence',
      hero_stutter_title: 'Centre des erreurs et saccades',
      btn_review_all: 'Tout vérifier',
      all_clear_msg: 'Les 6 zones analysées sont saines — aucun correctif urgent nécessaire.',
      scan_pill_running: 'Analyse {pct}%',
      scan_pill_fixes: '6 zones • {n} corrigible(s)',
      scan_pill_clean: '6 zones • Tout est sain',
      scan_live_intro: 'Vérification de 6 zones système (caches, démarrage et stabilité) :',
      scan_step_metrics: 'Santé CPU, RAM et disque',
      scan_step_junk: 'Caches temporaires et navigateurs',
      scan_step_dl: 'Anciens téléchargements et installateurs',
      scan_step_dups: 'Espace disque et SSD',
      scan_step_security: 'Sécurité Windows',
      scan_step_startup: 'Applications au démarrage',
      scan_step_bg: 'Services d’arrière-plan et sécurité',
      scan_st_done: 'Vérifié ✓',
      scan_st_active: 'Analyse...',
      scan_st_wait: 'En attente',
      scan_audit_clean: 'Propre ✓',
      scan_audit_none: 'Aucun ✓',
      scan_audit_apps: '{n} applis',
      scan_audit_svcs: '{n} services',
      scan_audit_def_on: 'Defender actif',
      scan_audit_def_off: 'Defender inactif',
      scan_fixable_heading: 'Éléments corrigibles ({n})',
      qt_storage_sub: 'Caches temporaires et navigateurs',
      qt_dns_sub: 'Trouver le DNS le plus rapide et réduire le ping',
      qt_startup_sub: 'Applications au démarrage et vitesse',
      qt_errors_sub: 'Identifier la cause des lags et plantages',

      nav_home: 'Vue d’ensemble',
      nav_cleanup: 'Stockage',
      nav_dns: 'DNS intelligent',
      nav_errors: 'Centre d’erreurs',
      nav_backups: 'Sauvegardes',
      nav_tools: 'Applications',
      nav_system: 'Système',

      dns_title: 'DNS intelligent et réseau',
      dns_sub: 'Mesure la vitesse de résolution DNS (première connexion) et applique avec sauvegarde automatique.',
      btn_dns_flush: 'Vider le cache DNS',
      btn_dns_bench: 'Tester la vitesse DNS',
      dns_list_title: 'Fournisseurs DNS',
      dns_ready_pill: 'Prêt',
      dns_testing: 'Test en cours...',
      dns_loading_title: 'Chargement des serveurs DNS et vérification du réseau...',
      dns_loading_sub: 'Détection de votre carte réseau active et préparation des tests de latence.',
      dns_safe_note: 'Vos paramètres DNS précédents sont sauvegardés avant toute modification.',
      btn_dns_revert_snap: 'Restaurer le DNS précédent',
      btn_dns_revert_auto: 'Rétablir en automatique (DHCP)',
      dns_adapter: 'Carte réseau active',
      dns_current: 'DNS actuel',
      dns_mode: 'Configuration',
      dns_dhcp: 'Automatique (DHCP)',
      dns_static: 'DNS manuel',
      dns_fastest_pick: 'DNS le plus rapide pour votre connexion : {name} ({ms} ms)',
      dns_apply_fastest: 'Appliquer le plus rapide',
      dns_active_tag: 'Actif',
      dns_btn_active: 'Actif ✓',
      dns_rank_best: 'Le plus rapide',
      dns_qual_excellent: 'Excellent',
      dns_qual_good: 'Bon',
      dns_qual_moderate: 'Moyen',
      dns_qual_slow: 'Lent',
      dns_qual_unreach: 'Injoignable',
      dns_qual_measuring: 'Mesure...',

      netq_title: 'Qualité de connexion et mode faible latence',
      netq_sub: 'Indépendant du DNS — mesure le ping ICMP, la gigue, le bufferbloat et optimise les paquets TCP/IP Windows.',
      netq_ready_pill: 'Prêt',
      btn_netq_test: 'Lancer le test qualité',
      netq_servers_title: 'Serveurs classés par ping',
      netq_tcp_title: 'Mode faible latence TCP/IP Windows',
      btn_netq_apply: 'Appliquer faible latence',
      btn_netq_revert: 'Rétablir par défaut',
      netq_optimized: 'Faible latence active',
      netq_standard: 'Windows par défaut',
      netq_ping: 'Ping moyen',
      netq_jitter: 'Gigue',
      netq_loss: 'Perte de paquets',
      netq_bloat: 'Bufferbloat',
      netq_no_test: 'Cliquez sur « Lancer le test qualité » pour mesurer le ping, la gigue et la perte de paquets.',

      cleanup_title: 'Stockage et nettoyage',
      cleanup_sub: 'Nettoyez les caches temporaires et navigateurs sur C: avec sauvegarde automatique. Vos documents ne sont jamais touchés.',
      btn_sel_all: 'Tout sélectionner',
      btn_sel_none: 'Effacer la sélection',
      btn_undo_last: 'Annuler le dernier',
      btn_scan_c: 'Réanalyser C:',
      tab_cookies: 'Caches et temporaires',
      tab_storage: 'Santé disque et SSD',
      tab_dups: 'Fichiers en double',
      tab_downloads: 'Anciens téléchargements',
      tab_devdisks: 'Caches développeur',
      cleanup_safe_note: 'Les fichiers nettoyés sont d’abord sauvegardés et restaurables à tout moment.',
      btn_undo: 'Annuler',
      btn_clean_now: 'Nettoyer la sélection',
      btn_cleaning: 'Nettoyage...',
      recycled_summary: '{n} fichier(s) ({size}) déplacé(s) vers la Corbeille.',
      recycled_none: 'Impossible de déplacer la sélection vers la Corbeille (fichier en cours d’utilisation ou déjà supprimé).',
      dup_safe_note: 'Les copies sélectionnées sont envoyées dans la Corbeille Windows, pas supprimées définitivement.',
      btn_recycle_dups: 'Mettre à la Corbeille',
      btn_dl_select_rec: 'Sélectionner recommandés',
      dl_safe_note: 'Les fichiers sélectionnés sont déplacés en toute sécurité vers la Corbeille Windows.',
      devdisks_title: 'Caches développeur et modèles locaux (lecture seule)',
      devdisks_sub: 'Inspectez l’espace utilisé par Ollama, HuggingFace, WSL2, npm et Docker.',
      selected_summary: '{n} sélectionné(s) ({size})',
      nothing_selected: 'Aucune sélection',
      empty_cleanup: 'Aucun élément de cache temporaire trouvé pour le moment.',
      empty_dups: 'Aucun fichier en double détecté sur C:.',
      empty_downloads: 'Aucun fichier oublié ou non ouvert trouvé dans Téléchargements pour cette période.',
      dl_filter_30: 'Non ouverts 30+ j',
      dl_filter_60: '60+ jours',
      dl_filter_14: '14+ jours',
      dl_filter_all: 'Tous les fichiers',
      dl_stats_summary: '{n} fichier(s) • {size}',
      ctx_show_location: 'Afficher l’emplacement du fichier',
      ctx_copy_path: 'Copier le chemin du fichier',
      ctx_path_copied: 'Chemin du fichier copié dans le presse-papiers.',
      ctx_recycle_one: 'Déplacer vers la Corbeille',
      empty_devdisks: 'Aucun cache développeur volumineux détecté.',
      cookie_warn_tag: 'Déconnecte les sites',
      protected_tag: 'Protégé',

      backup_title: 'Sauvegardes et restauration',
      backup_sub: 'Chaque réglage modifié ou nettoyage crée automatiquement un point de restauration.',
      btn_manual_snap: 'Créer une sauvegarde',
      btn_recycle_bin: 'Corbeille',
      value_ledger_title: 'Résumé d’activité',
      val_freed: 'Espace libéré',
      val_modes: 'Modes appliqués',
      val_startup: 'Réglages démarrage',
      val_snaps: 'Total sauvegardes',
      snap_list_title: 'Instantanés des réglages',
      undo_list_title: 'Sauvegardes des fichiers nettoyés',
      empty_snaps: 'Aucun instantané de réglage pour le moment.',
      empty_vault: 'Aucune sauvegarde de nettoyage pour le moment.',
      reverted_tag: 'Restauré',
      purged_tag: 'Supprimé',

      tool_stutter: 'Centre d’erreurs',
      tool_startup: 'Applications au démarrage',
      tool_uninstaller: 'Désinstalleur d’applis',
      tool_specs: 'Matériel',
      tool_thermal: 'Températures',
      tool_drv: 'Pilotes',
      tool_sys: 'Intégrité du système',
      tool_bloat: 'Charge d’arrière-plan',
      tool_opt: 'Optimisations',

      uninst_title: 'Désinstalleur d’applications',
      uninst_sub: 'Désinstallez proprement, détectez les fichiers et clés de registre résiduels ou forcez la suppression.',
      uninst_desktop: 'Bureau',
      uninst_store: 'Microsoft Store',
      uninst_search_ph: 'Tapez pour filtrer les programmes...',
      uninst_col_name: 'Nom du programme',
      uninst_col_size: 'Taille',
      uninst_col_date: 'Installé le',
      uninst_footer_total: '{n} programmes pour une taille totale de {size}',
      uninst_footer_hint: 'Clic droit ou boutons • Double-clic pour désinstaller',
      uninst_empty: 'Aucune application installée correspondante trouvée.',
      uninst_btn_uninstall: 'Désinstaller',
      uninst_btn_force: 'Suppression forcée',
      uninst_btn_scan_lo: 'Chercher résidus',
      uninst_btn_folder: 'Dossier d’installation',
      uninst_btn_copy_reg: 'Copier le chemin du registre',
      uninst_reg_copied: 'Chemin du registre copié dans le presse-papiers.',
      uninst_protected_badge: 'Système / Pilote',
      uninst_launching: 'Lancement du désinstalleur officiel de « {name} » — en attente de fin...',
      uninst_scanning_force: 'Analyse du dossier d’installation, d’AppData et du registre pour « {name} »...',
      uninst_modal_post: 'Analyse des résidus — {name}',
      uninst_modal_force: 'Suppression forcée — {name}',
      uninst_perm_notice: 'Suppression définitive : les dossiers, fichiers et clés de registre sélectionnés sont supprimés directement (sans Corbeille ni sauvegarde).',
      uninst_kill_procs: 'Fermer les processus actifs dans le dossier : {procs}',
      uninst_rescan: 'Réanalyser les résidus',
      uninst_purge_btn: 'Supprimer définitivement',
      uninst_purging: 'Suppression définitive...',
      uninst_no_leftovers: 'Aucun fichier ni entrée de registre résiduel trouvé — parfaitement propre !',
      uninst_sel_summary: '{n} sélectionné(s) ({fs} fichier/dossier, {reg} registre)',
      uninst_none_selected: 'Sélectionnez au moins un élément résiduel à supprimer.',
      uninst_kind_folder: 'Dossier',
      uninst_kind_file: 'Fichier',
      uninst_kind_reg: 'Registre',

      fix_modal_title: 'Vérifier et corriger',
      dryrun_title: 'Confirmer les modifications du mode',
      dryrun_sub: 'Choisissez les réglages à appliquer. Les cases décochées ne seront PAS modifiées.',
      dryrun_optin_badge: 'Optionnel (décoché)',
      dryrun_optimal_badge: 'Déjà optimal',
      dryrun_will_change: 'Sera mis à jour',
      dryrun_meta_orig: 'Vos réglages Windows d’origine sont sauvegardés automatiquement. Vous pouvez les rétablir à tout moment via « Rétablir l’origine ».',
      dryrun_none_selected: 'Sélectionnez au moins un élément à appliquer.',
      dryrun_select_all: 'Tout sélectionner',
      dryrun_select_safe: 'Recommandés uniquement',
      dryrun_saved_note: 'Votre dernière sélection pour ce mode a été restaurée.',

      explain_what: 'Qu’est-ce que c’est ?',
      explain_impact: 'Quel est l’impact ?',
      explain_undo: 'Est-ce réversible ?',

      diag_title: 'Rapport de diagnostic',
      diag_sub: 'Résumé respectueux de la vie privée (noms d’utilisateur, IP et SID masqués).',
      diag_copied: 'Copié dans le presse-papiers.',

      settings_title: 'Paramètres',
      settings_sub: 'Apparence, langue, comportement au démarrage et mises à jour',
      set_theme_title: 'Apparence',
      set_theme_sub: 'Choisissez Émeraude sombre (par défaut), Crème clair ou le thème Windows.',
      set_lang_title: 'Langue',
      set_lang_sub: 'Suit automatiquement la langue de Windows ou choix manuel.',
      lang_auto: 'Automatique (Windows)',
      theme_light: 'Clair',
      theme_dark: 'Sombre',
      theme_system: 'Système',
      set_guard_title: 'Alertes d’anomalies en direct',
      set_guard_sub: 'Avertir en cas de pic imprévu du CPU, de la RAM ou des températures.',
      guard_on: 'Activé',
      guard_off: 'Désactivé',
      set_autostart_title: 'Démarrer avec Windows (arrière-plan)',
      set_autostart_sub: 'Lancer réduit dans la zone de notification à l’ouverture de session.',
      autostart_on: 'Activé',
      autostart_off: 'Désactivé',
      ecoqos_title: 'Limitation d’arrière-plan EcoQoS',
      ecoqos_sub: 'Réduit la priorité CPU des processus inactifs en mode Jeu et Travail.',
      set_update_title: 'Vérifier les mises à jour (GitHub)',
      set_update_sub: 'Dépôt facultatif (propriétaire/dépôt) pour vérifier les nouvelles versions.',
      set_diag_title: 'Rapport de diagnostic',
      set_diag_sub: 'Exporter un résumé système anonymisé.',

      exit_title: 'Fermer Core Optimizer ?',
      exit_desc: 'Voulez-vous vraiment quitter l’application ?',
      exit_recycle_note: 'Vous avez déplacé {n} élément(s) ({size}) vers la Corbeille pendant cette session. Vérifiez-les si besoin — pour libérer réellement l’espace disque, vous pouvez vider la Corbeille avant de quitter.',
      exit_recycle_extra: 'La Corbeille Windows contient au total {bn} élément(s) ({bsize}), y compris des fichiers antérieurs. Vérifiez avant de vider.',
      exit_btn_open_bin: 'Ouvrir la Corbeille',
      exit_btn_empty: 'Vider et quitter',

      loading: 'Chargement...',
      err_request: 'Échec de la requête. Veuillez réessayer.',
      restored_orig_ok: 'Paramètres Windows d’origine restaurés.',

      stutter_score: 'Stabilité du journal',
      stutter_events: 'Événements inspectés',
      stutter_critical: 'Critiques',
      stutter_warnings: 'Avertissements',
      stutter_none: 'Aucun plantage ou blocage détecté sur cette période.',
      stutter_cause: 'Cause',
      stutter_fix: 'Correctif recommandé',
      stutter_btn_fix: 'Inspecter et corriger',
      stutter_modal_fixes_title: 'Correctifs en 1 clic',
      stutter_modal_apply: 'Appliquer les correctifs',
      stutter_modal_applied: 'Appliqué ✓',
      stutter_resolved_badge: 'Résolu ✓',
      stutter_tab_active: 'Problèmes actifs ({n})',
      stutter_tab_resolved: 'Résolus ({n})',
      stutter_all_resolved: 'Tous les problèmes détectés ont été résolus ✓',
      stutter_verdict_crit: '{n} problème(s) critique(s) restant(s)',
      stutter_verdict_warn: '{n} avertissement(s) restant(s)',
      stutter_resolved_empty: 'Aucun problème résolu pour le moment.',
      stutter_btn_reopen: 'Remettre en actif',
      stutter_resolved_at: 'Résolu le : {ts}',
      stutter_modal_running: 'Application...',
      stutter_modal_raw_log: 'Afficher le journal brut Windows ({n})',
      stutter_modal_done: '{n} action(s) de correction terminée(s).',
      stutter_sev_crit: 'Critique',
      stutter_sev_warn: 'Avertissement',
      stutter_sev_info: 'Info',
      stutter_24h: '24h',
      stutter_72h: '72h',
      stutter_7d: '7j',
      startup_search_ph: 'Rechercher une appli ou tâche au démarrage...',
      startup_all: 'Tout',
      startup_apps: 'Démarrage',
      startup_tasks: 'Tâches planifiées',
      startup_high: 'Impact élevé',
      startup_disabled: 'Désactivé',
      startup_protected: 'Protégé système',
      startup_boot_title: 'Impact estimé sur le temps de démarrage',
      startup_before: 'Avant optimisation',
      startup_after: 'Estimation actuelle',
      startup_saved: 'Gain : {sec} s ({pct}% plus rapide)',
      startup_potential: 'Jusqu’à {sec} s supplémentaires peuvent être gagnées en désactivant les éléments à impact élevé.',
      startup_locked: 'Protégé système',
      startup_uac_disable: 'Désactiver (UAC)',
      startup_uac_enable: 'Activer (UAC)',
      startup_details_tip: 'Voir les détails',
      thermal_cpu: 'Processeur (CPU)',
      thermal_gpu: 'Carte graphique (GPU)',
      thermal_mobo: 'Carte mère',
      thermal_live: 'Capteur direct',
      thermal_est: 'Estimé',
      thermal_cooling_title: 'Stratégie de refroidissement Windows (SYSCOOLPOL)',
      thermal_cooling_sub: 'Les courbes de ventilateurs restent contrôlées par le BIOS. Les modes ne modifient jamais vos ventilateurs.',
      thermal_active: 'Actif (par défaut)',
      thermal_passive: 'Passif (silencieux)',
      drv_title: 'Pilotes matériels',
      drv_open_official: 'Site officiel',
      drv_check_updates: 'Vérifier les mises à jour',
      drv_checking: 'Interrogation de Windows Update…',
      drv_stat_outdated: 'Obsolètes / MAJ',
      drv_stat_check: 'À vérifier',
      drv_stat_ok: 'À jour',
      drv_current_lbl: 'Installé',
      drv_latest_lbl: 'Dernière (Windows Update)',
      drv_latest_unchecked: 'Pas encore vérifié',
      drv_latest_uptodate: 'À jour via Windows Update',
      drv_update_avail: 'Mise à jour dispo',
      drv_wu_disclaimer: 'Windows Update n’est interrogé que lorsque vous cliquez sur Vérifier. Les pilotes GPU jour 1 peuvent arriver plus tôt chez le fabricant.',
      drv_copy_ver: 'Copier',
      drv_copied: 'Copié : {v}',
      drv_checked_at: 'Vérifié à {ts} ({n} MAJ)',
      drv_verify_vendor: 'Vérifier sur le site officiel',
      sys_title: 'Intégrité du système Windows',
      sys_run_sfc: 'Vérification SFC en lecture seule (UAC)',
      bloat_title: 'Charge d’arrière-plan et services',
      bloat_services: 'Services actifs',
      bloat_defender: 'Windows Defender',
      bloat_on: 'Actif',
      bloat_off: 'Inactif',
      opt_title: 'Réglages système',
      opt_apply_all: 'Appliquer tout ce qui est recommandé',
      opt_optimal: 'Optimal',
      opt_preview: 'Aperçu',
      disk_drives: 'Lecteurs',
      disk_smart: 'Santé SSD / Disque (S.M.A.R.T.)',
      disk_heavy: 'Gros consommateurs système',
      disk_map: 'Carte d’espace',
      disk_up: 'Dossier parent',
      specs_cpu: 'Processeur',
      specs_ram: 'Mémoire RAM installée',
      specs_gpu: 'Carte graphique',
      specs_mobo: 'Carte mère',
      specs_bios: 'BIOS',
      specs_os: 'Système d’exploitation',
      specs_sub: 'Composants matériels et aperçu de la plateforme',
      specs_copy_btn: 'Copier la config',
      specs_copied: 'Configuration matérielle copiée dans le presse-papiers.',
      specs_top_ram: 'Processus les plus gourmands en RAM',
      free_gb_unit: '{free} Go libres / {total} Go',
      proc_count_unit: '{n} processus • {mb} Mo',
      redacted_count: '{n} masqué(s)',
      prof_gaming: 'Jeu',
      prof_balanced: 'Équilibré',
      prof_work: 'Travail',
      anom_captured_title: 'Capturé lors du pic',
      anom_live_cpu_title: 'Processus CPU les plus actifs en direct',
      anom_live_ram_title: 'Processus RAM les plus gourmands en direct',
      anom_solutions_title: 'Actions recommandées',
      anom_cpu_tip_1: 'Utilisez EcoQoS ci-dessous pour abaisser la priorité CPU des assistants d’arrière-plan sans fermer vos applis (100 % réversible).',
      anom_cpu_tip_2: 'Lors d’un lancement de jeu, d’une compilation, d’une analyse Defender (MsMpEng.exe) ou d’une mise à jour Windows, un bref pic à 100 % est normal.',
      anom_cpu_tip_3: 'Vérifiez Applications au démarrage ou Charge d’arrière-plan pour désactiver les programmes lourds inutiles.',
      anom_ram_tip_1: 'Fermez les onglets de navigateur inutilisés ou les applis gourmandes listées ci-dessus.',
      anom_ram_tip_2: 'Appliquez les correctifs recommandés pour libérer en toute sécurité la mémoire en veille.',
      anom_btn_ecoqos: 'Limiter l’arrière-plan (EcoQoS)',
      anom_btn_bloat: 'Ouvrir Charge d’arrière-plan',
      anom_btn_stutter: 'Ouvrir le Centre d’erreurs',
      anom_btn_fixes: 'Ouvrir les correctifs recommandés',
      anom_no_culprits: 'Le pic s’est terminé rapidement — la liste en direct est affichée ci-dessous.',
      anom_ecoqos_done: 'Processus d’arrière-plan limités en toute sécurité via EcoQoS.',
      anom_diag_title: "Diagnostic et solution",
      anom_cooldown_note: "Mis en sourdine {min} min pour éviter les répétitions.",
      anom_tag_protected: "Protégé",
      anom_tag_throttled: "Limité ✓",
      anom_btn_throttle: "Limiter",
      anom_btn_throttle_proc: "Limiter {name} (EcoQoS)",
      anom_btn_lighten_bg: "Alléger le fond ({app} protégé)",
      anom_btn_trim_ram: "Libérer la RAM en fond",
      anom_btn_revert_eco: "Annuler EcoQoS",
      anom_btn_snooze: "Muet 1 h",
      anom_btn_startup: "Applications au démarrage",
      anom_snoozed_toast: "Alertes pour {target} désactivées pendant {min} min.",
      anom_fix_throttled_ok: "{name} ({n} processus) placé en mode Efficacité — réversible en 1 clic.",
      anom_fix_throttled_fail: "{name} ne s'exécute plus ou requiert des droits administrateur.",
      anom_fix_protected: "{name} est un jeu ou processus système protégé et ne peut pas être limité.",
      anom_fix_bg_none: "Aucun processus d'arrière-plan supplémentaire à limiter.",
      anom_fix_ram_ok: "{n} processus en arrière-plan allégé(s) (~{mb} Mo libérés).",
      anom_fix_ram_none: "Aucun processus inactif ne nécessitait d'allègement mémoire.",
      anom_fix_reverted: "EcoQoS annulé — {n} processus rétabli(s) en priorité normale.",
      anom_d_game_bg_why: "{bg} ({bgPct} %) consomme beaucoup de CPU pendant que vous jouez à {app}. C'est la cause probable des saccades.",
      anom_d_game_bg_s1: "Limitez {bg} avec EcoQoS ci-dessous — {app} reste totalement intact.",
      anom_d_game_bg_s2: "Fermez les onglets, overlays ou téléchargements inutiles dans {bg}.",
      anom_d_game_why: "Votre jeu actif {app} ({pct} %) utilise lui-même le CPU. C'est normal, aucun processus d'arrière-plan lourd détecté.",
      anom_d_game_s1: "{app} est protégé et ne sera pas limité. Vous pouvez alléger les apps secondaires ci-dessous.",
      anom_d_game_s2: "En cas de saccades, limitez les FPS en jeu (ex. fps_max) ou baissez les ombres/particules.",
      anom_d_heavy_why: "{app} ({pct} %) exécute une tâche lourde (rendu, compilation ou encodage). C'est normal jusqu'à la fin.",
      anom_d_heavy_s1: "Allégez l'arrière-plan ci-dessous pour garder le PC fluide pendant {app}.",
      anom_d_defender_why: "Windows Defender ({app}) effectue une analyse ({pct} %). Windows le protège contre la limitation.",
      anom_d_defender_s1: "L'analyse dure 2 à 5 min. Ajoutez votre dossier de jeux aux exclusions Sécurité Windows si besoin.",
      anom_d_update_why: "Windows Update ({app}) installe des mises à jour en arrière-plan ({pct} %).",
      anom_d_update_s1: "Laissez-le terminer puis redémarrez dès que possible sans le forcer à fermer.",
      anom_d_search_why: "Windows Search ({app}) indexe les fichiers ({pct} %).",
      anom_d_search_s1: "L'indexation se calme d'elle-même en quelques minutes.",
      anom_d_browser_why: "Le navigateur {app} ({pct} %) utilise beaucoup de CPU (vidéo, onglet lourd ou extension).",
      anom_d_browser_s1: "Limitez {app} avec EcoQoS ci-dessous (vos onglets restent ouverts).",
      anom_d_browser_s2: "Mettez en pause les vidéos en arrière-plan ou fermez les onglets inactifs.",
      anom_d_launcher_why: "Le lanceur / overlay {app} ({pct} %) est actif en arrière-plan.",
      anom_d_launcher_s1: "Limitez {app} avec EcoQoS — votre jeu continue normalement.",
      anom_d_launcher_s2: "Mettez en pause les téléchargements ou désactivez l'overlay en jeu.",
      anom_d_cloud_why: "La synchronisation cloud {app} ({pct} %) transfère ou indexe des fichiers.",
      anom_d_cloud_s1: "Limitez {app} ci-dessous ou suspendez la synchronisation pendant le jeu.",
      anom_d_voice_why: "L'app audio / stream {app} ({pct} %) consomme du CPU (partage d'écran, enregistrement).",
      anom_d_voice_s1: "{app} est protégé pour éviter les coupures. Désactivez le partage d'écran ou l'overlay inutile.",
      anom_d_sys_why: "Le processus Windows {app} ({pct} %) gère pilotes, audio ou maintenance. Il est protégé.",
      anom_d_sys_s1: "Ouvrez le Centre d'erreurs ou redémarrez le PC si la session est longue.",
      anom_d_app_why: "{app} ({pct} %) est la principale cause de la charge CPU actuelle.",
      anom_d_app_s1: "Limitez {app} avec EcoQoS sans le fermer — réversible en 1 clic.",
      anom_d_app_s2: "Désactivez {app} dans Applications au démarrage s'il est inutile.",
      anom_d_ram_why: "{app} consomme le plus de mémoire ({mb} Mo), portant la RAM à {pct} %.",
      anom_d_ram_s1: "Libérez la RAM en arrière-plan ci-dessous sans fermer vos apps.",
      anom_d_ram_s2: "Fermez les onglets ou apps lourds si la RAM reste au-dessus de 85 %.",
      anom_d_clean_why: "Le pic est déjà retombé — aucun processus ne sature actuellement le CPU.",
      anom_d_clean_s1: "Allégez l'arrière-plan ci-dessous ou consultez le Centre d'erreurs.",
    },
    ru: {
      btn_scan: 'Сканировать ПК',
      btn_scanning: 'Сканирование...',
      btn_close: 'Закрыть',
      btn_cancel: 'Отмена',
      btn_done: 'Готово',
      btn_refresh: 'Обновить',
      btn_apply: 'Применить',
      btn_apply_selected: 'Применить выбранное',
      btn_approve_fix: 'Применить исправление',
      btn_inspect: "Проверить и решить",
      btn_fix: 'Исправить',
      btn_go_section: 'Перейти к разделу',
      btn_review_apply: 'Проверить и применить',
      btn_active_reconfig: 'Активен — Настроить',
      btn_restore_original: 'Вернуть исходные',
      btn_restore: 'Восстановить',
      btn_delete: 'Удалить',
      btn_purge: 'Удалить копию',
      btn_open_folder: 'Открыть папку',
      btn_copy: 'Копировать',
      btn_save_desktop: 'Сохранить на рабочий стол',
      btn_export: 'Экспорт',
      btn_check: 'Проверить',
      btn_enable: 'Включить',
      btn_disable: 'Отключить',
      btn_yes: 'Да',
      btn_no: 'Нет',

      kpi_cpu: 'Нагрузка ЦП',
      kpi_ram: 'Память (ОЗУ)',
      kpi_disk: 'Диск C: свободно',
      kpi_health: 'Здоровье системы',
      kpi_live: 'В реальном времени',
      kpi_in_use: 'Используется',
      kpi_system_drive: 'Системный диск',
      status_scanning: 'Сканирование...',
      scan_done_toast: 'Проверка системы завершена — Оценка здоровья: {score}/100',
      scan_c_starting: 'Сканирование диска C:, кэшей и состояния SSD...',
      scan_c_done_toast: 'Повторное сканирование C: завершено — обновлено элементов: {n}.',
      status_good: 'В порядке',
      status_fair: 'Требует внимания',
      status_poor: 'Рекомендуется действие',
      issues_found: 'Готово исправлений: {n}',
      no_issues: 'Срочных проблем нет',

      modes_title: 'Режимы производительности',
      modes_sub: 'Автоматически распределяет ресурсы под текущие задачи или позволяет выбрать профиль вручную в любой момент.',
      sf_title: 'Умная оптимизация',
      sf_pill_on: 'Умная оптимизация: Вкл.',
      sf_pill_off: 'Умная оптимизация: Выкл.',
      sf_sub: 'Динамически подстраивает ресурсы системы под текущие задачи активных приложений и игр, а после завершения плавно возвращает исходное состояние.',
      sf_watching: 'Мониторинг',
      sf_active_app: 'Фокус: {app}',
      sf_off_badge: 'Выкл.',
      sf_configure: 'Настроить',
      sf_revert_now: 'Вернуть сейчас',
      sf_modal_title: 'Умная оптимизация',
      sf_modal_sub: 'Интеллектуальное распределение ресурсов в реальном времени с автовозвратом',
      sf_safety_note: 'Схема питания, напряжение и кривые вентиляторов BIOS никогда не изменяются. Процессы игр не затрагиваются (безопасно для античита).',
      sf_mode_label: 'Режим срабатывания',
      sf_mode_sub: 'Применять автоматически при запуске или сначала предлагать.',
      sf_mode_auto: 'Автоприменение (рекомендуется)',
      sf_mode_suggest: 'Только предлагать',
      sf_autorevert_title: 'Автовозврат при закрытии',
      sf_autorevert_sub: 'Возвращает эффекты рабочего стола и приоритеты через 12 с после выхода.',
      sf_custom_title: 'Свои отслеживаемые программы (.exe)',
      sf_custom_sub: 'Игры и ресурсоёмкие приложения распознаются автоматически. При желании добавьте свои исполняемые файлы (.exe) ниже:',
      sf_custom_add: 'Добавить',
      sf_saved_toast: 'Умная оптимизация обновлена.',
      mode_active_pill: 'Активен: {name}',
      home_issues_title: 'Сводка проверки системы',
      home_tools_title: 'Основные и быстрые инструменты',
      badge_featured: 'Главное',
      hero_dns_title: 'Умный DNS и пинг',
      hero_stutter_title: 'Центр ошибок и фризов',
      btn_review_all: 'Проверить всё',
      all_clear_msg: 'Все 6 проверенных областей в порядке — срочных исправлений не требуется.',
      scan_pill_running: 'Проверка {pct}%',
      scan_pill_fixes: '6 областей • {n} можно исправить',
      scan_pill_clean: '6 областей • Всё чисто',
      scan_live_intro: 'Проверка 6 системных областей (кэш, автозагрузка и стабильность):',
      scan_step_metrics: 'Состояние ЦП, ОЗУ и диска',
      scan_step_junk: 'Временные файлы и кэш браузеров',
      scan_step_dl: 'Старые загрузки и установщики',
      scan_step_dups: 'Место на диске и SSD',
      scan_step_security: 'Безопасность Windows',
      scan_step_startup: 'Автозагрузка и скорость запуска',
      scan_step_bg: 'Фоновые службы и защита',
      scan_st_done: 'Проверено ✓',
      scan_st_active: 'Проверка...',
      scan_st_wait: 'В очереди',
      scan_audit_clean: 'Чисто ✓',
      scan_audit_none: 'Нет ✓',
      scan_audit_apps: '{n} прилож.',
      scan_audit_svcs: '{n} служб',
      scan_audit_def_on: 'Defender вкл.',
      scan_audit_def_off: 'Defender выкл.',
      scan_fixable_heading: 'Что можно исправить ({n})',
      qt_storage_sub: 'Временные файлы и кэш браузеров',
      qt_dns_sub: 'Найти быстрый DNS и снизить пинг',
      qt_startup_sub: 'Автозагрузка и ускорение запуска',
      qt_errors_sub: 'Найти причины лагов и вылетов',

      nav_home: 'Обзор',
      nav_cleanup: 'Хранилище',
      nav_dns: 'Умный DNS',
      nav_errors: 'Центр ошибок',
      nav_backups: 'Резервные копии',
      nav_tools: 'Приложения',
      nav_system: 'Система',

      dns_title: 'Умный DNS и сеть',
      dns_sub: 'Измеряет скорость DNS-запросов (первичное подключение) и применяет с автобэкапом.',
      btn_dns_flush: 'Очистить кэш DNS',
      btn_dns_bench: 'Тест скорости DNS',
      dns_list_title: 'DNS-провайдеры',
      dns_ready_pill: 'Готово',
      dns_testing: 'Тестирование...',
      dns_loading_title: 'Загрузка DNS-серверов и проверка сети...',
      dns_loading_sub: 'Определение активного сетевого адаптера и подготовка замера задержки.',
      dns_safe_note: 'Предыдущие настройки DNS автоматически сохраняются перед любым изменением.',
      btn_dns_revert_snap: 'Вернуть прежний DNS',
      btn_dns_revert_auto: 'Сбросить на авто (DHCP)',
      dns_adapter: 'Активный адаптер',
      dns_current: 'Текущий DNS',
      dns_mode: 'Конфигурация',
      dns_dhcp: 'Автоматически (DHCP)',
      dns_static: 'Ручной DNS',
      dns_fastest_pick: 'Самый быстрый DNS для вашего соединения: {name} ({ms} мс)',
      dns_apply_fastest: 'Применить самый быстрый',
      dns_active_tag: 'Активен',
      dns_btn_active: 'Активен ✓',
      dns_rank_best: 'Самый быстрый',
      dns_qual_excellent: 'Отлично',
      dns_qual_good: 'Хорошо',
      dns_qual_moderate: 'Средне',
      dns_qual_slow: 'Медленно',
      dns_qual_unreach: 'Недоступен',
      dns_qual_measuring: 'Измерение...',

      netq_title: 'Качество связи и режим низкой задержки',
      netq_sub: 'Не зависит от DNS — измеряет ICMP-пинг, джиттер, bufferbloat и ускоряет поток пакетов TCP/IP Windows.',
      netq_ready_pill: 'Готово',
      btn_netq_test: 'Запустить тест качества',
      netq_servers_title: 'Серверы по рейтингу пинга',
      netq_tcp_title: 'Режим низкой задержки TCP/IP Windows',
      btn_netq_apply: 'Включить низкую задержку',
      btn_netq_revert: 'Сбросить по умолчанию',
      netq_optimized: 'Низкая задержка активна',
      netq_standard: 'Стандарт Windows',
      netq_ping: 'Средний пинг',
      netq_jitter: 'Джиттер',
      netq_loss: 'Потеря пакетов',
      netq_bloat: 'Bufferbloat',
      netq_no_test: 'Нажмите «Запустить тест качества», чтобы измерить пинг, джиттер и потери пакетов.',

      cleanup_title: 'Хранилище и очистка',
      cleanup_sub: 'Безопасная очистка временных файлов и кэша браузеров на C: с резервной копией. Ваши документы не затрагиваются.',
      btn_sel_all: 'Выбрать всё',
      btn_sel_none: 'Снять выбор',
      btn_undo_last: 'Отменить последнее',
      btn_scan_c: 'Пересканировать C:',
      tab_cookies: 'Кэш и временные',
      tab_storage: 'Здоровье диска и SSD',
      tab_dups: 'Дубликаты файлов',
      tab_downloads: 'Старые загрузки',
      tab_devdisks: 'Кэши разработчика',
      cleanup_safe_note: 'Удаляемые файлы сначала резервируются и могут быть восстановлены в любой момент.',
      btn_undo: 'Отменить',
      btn_clean_now: 'Очистить выбранное',
      btn_cleaning: 'Очистка...',
      recycled_summary: 'Перемещено в Корзину: {n} файл(ов) ({size}).',
      recycled_none: 'Не удалось переместить выбранные файлы в Корзину (заняты или уже удалены).',
      dup_safe_note: 'Выбранные копии перемещаются в Корзину Windows, а не удаляются навсегда.',
      btn_recycle_dups: 'Переместить в Корзину',
      btn_dl_select_rec: 'Выбрать рекомендуемые',
      dl_safe_note: 'Выбранные файлы безопасно перемещаются в Корзину Windows.',
      devdisks_title: 'Кэши разработчика и локальных моделей (только чтение)',
      devdisks_sub: 'Просмотр объёма Ollama, HuggingFace, WSL2, npm и Docker.',
      selected_summary: 'Выбрано: {n} ({size})',
      nothing_selected: 'Ничего не выбрано',
      empty_cleanup: 'Временные файлы кэша сейчас не обнаружены.',
      empty_dups: 'Дубликаты файлов на диске C: не найдены.',
      empty_downloads: 'В папке «Загрузки» нет забытых или неоткрытых файлов за этот период.',
      dl_filter_30: 'Не открывались 30+ дн.',
      dl_filter_60: '60+ дней',
      dl_filter_14: '14+ дней',
      dl_filter_all: 'Все файлы',
      dl_stats_summary: '{n} файл(ов) • {size}',
      ctx_show_location: 'Показать в папке',
      ctx_copy_path: 'Копировать путь к файлу',
      ctx_path_copied: 'Путь к файлу скопирован в буфер обмена.',
      ctx_recycle_one: 'Переместить в Корзину',
      empty_devdisks: 'Крупные кэши разработчика не обнаружены.',
      cookie_warn_tag: 'Выход с сайтов',
      protected_tag: 'Защищено',

      backup_title: 'Резервные копии и восстановление',
      backup_sub: 'Каждое изменение настроек и очистка автоматически создают точку восстановления.',
      btn_manual_snap: 'Создать копию',
      btn_recycle_bin: 'Корзина',
      value_ledger_title: 'Сводка активности',
      val_freed: 'Освобождено места',
      val_modes: 'Применено режимов',
      val_startup: 'Правки автозагрузки',
      val_snaps: 'Всего копий',
      snap_list_title: 'Снимки настроек',
      undo_list_title: 'Копии очищенных файлов',
      empty_snaps: 'Снимков настроек пока нет.',
      empty_vault: 'Копий очищенных файлов пока нет.',
      reverted_tag: 'Восстановлено',
      purged_tag: 'Удалено',

      tool_stutter: 'Центр ошибок',
      tool_startup: 'Автозагрузка',
      tool_uninstaller: 'Удаление программ',
      tool_specs: 'Оборудование',
      tool_thermal: 'Температуры',
      tool_drv: 'Драйверы',
      tool_sys: 'Целостность системы',
      tool_bloat: 'Фоновая нагрузка',
      tool_opt: 'Тонкие настройки',

      uninst_title: 'Удаление программ',
      uninst_sub: 'Чистое удаление приложений, поиск остатков в файлах и реестре или принудительное удаление.',
      uninst_desktop: 'Рабочий стол',
      uninst_store: 'Microsoft Store',
      uninst_search_ph: 'Введите название для поиска...',
      uninst_col_name: 'Название программы',
      uninst_col_size: 'Размер',
      uninst_col_date: 'Дата установки',
      uninst_footer_total: 'Всего программ: {n}, общий размер: {size}',
      uninst_footer_hint: 'Правый клик или кнопки • Двойной клик для удаления',
      uninst_empty: 'Подходящие установленные программы не найдены.',
      uninst_btn_uninstall: 'Удалить',
      uninst_btn_force: 'Принудительное удаление',
      uninst_btn_scan_lo: 'Найти остатки',
      uninst_btn_folder: 'Папка установки',
      uninst_btn_copy_reg: 'Копировать путь реестра',
      uninst_reg_copied: 'Путь реестра скопирован в буфер обмена.',
      uninst_protected_badge: 'Система / Драйвер',
      uninst_launching: 'Запуск штатного деинсталлятора «{name}» — ожидание завершения...',
      uninst_scanning_force: 'Поиск папки установки, AppData и ключей реестра для «{name}»...',
      uninst_modal_post: 'Поиск остатков — {name}',
      uninst_modal_force: 'Принудительное удаление — {name}',
      uninst_perm_notice: 'Безвозвратное удаление: выбранные папки, файлы и ключи реестра удаляются напрямую (без Корзины и копий).',
      uninst_kill_procs: 'Закрыть запущенные процессы в папке программы: {procs}',
      uninst_rescan: 'Повторить поиск',
      uninst_purge_btn: 'Удалить выбранное навсегда',
      uninst_purging: 'Безвозвратное удаление...',
      uninst_no_leftovers: 'Остаточных файлов и записей реестра не найдено — всё чисто!',
      uninst_sel_summary: 'Выбрано: {n} ({fs} файл/папка, {reg} реестр)',
      uninst_none_selected: 'Выберите хотя бы один остаточный элемент для удаления.',
      uninst_kind_folder: 'Папка',
      uninst_kind_file: 'Файл',
      uninst_kind_reg: 'Реестр',

      fix_modal_title: 'Проверка и исправление',
      dryrun_title: 'Подтверждение изменений режима',
      dryrun_sub: 'Выберите параметры для применения. Неотмеченные пункты изменены НЕ будут.',
      dryrun_optin_badge: 'По желанию (снято)',
      dryrun_optimal_badge: 'Уже оптимально',
      dryrun_will_change: 'Будет обновлено',
      dryrun_meta_orig: 'Исходные настройки Windows сохраняются автоматически. Их можно вернуть в любой момент кнопкой «Вернуть исходные».',
      dryrun_none_selected: 'Выберите хотя бы один пункт для применения.',
      dryrun_select_all: 'Выбрать всё',
      dryrun_select_safe: 'Только рекомендуемые',
      dryrun_saved_note: 'Восстановлен ваш последний выбор для этого режима.',

      explain_what: 'Что это такое?',
      explain_impact: 'Что изменится?',
      explain_undo: 'Можно ли откатить?',

      diag_title: 'Диагностический отчёт',
      diag_sub: 'Безопасная сводка (имена пользователей, IP и SID удалены).',
      diag_copied: 'Скопировано в буфер обмена.',

      settings_title: 'Настройки',
      settings_sub: 'Оформление, язык, автозапуск и обновления',
      set_theme_title: 'Оформление',
      set_theme_sub: 'Выберите Тёмный изумруд (по умолчанию), Тёплый кремовый светлый или тему Windows.',
      set_lang_title: 'Язык',
      set_lang_sub: 'Автоматически определяет язык Windows или выбирается вручную.',
      lang_auto: 'Авто (Windows)',
      theme_light: 'Светлая',
      theme_dark: 'Тёмная',
      theme_system: 'Системная',
      set_guard_title: 'Оповещения об аномалиях',
      set_guard_sub: 'Предупреждать о резких скачках ЦП, ОЗУ или температуры.',
      guard_on: 'Включено',
      guard_off: 'Выключено',
      set_autostart_title: 'Запуск с Windows (в трее)',
      set_autostart_sub: 'Запускать свёрнутым в области уведомлений при входе в систему.',
      autostart_on: 'Вкл.',
      autostart_off: 'Выкл.',
      ecoqos_title: 'Фоновое ограничение EcoQoS',
      ecoqos_sub: 'Снижает приоритет ЦП для фоновых процессов в режимах «Игра» и «Работа».',
      set_update_title: 'Проверка обновлений (GitHub)',
      set_update_sub: 'Необязательный репозиторий (owner/repo) для проверки новых версий.',
      set_diag_title: 'Диагностический отчёт',
      set_diag_sub: 'Экспорт обезличенной сводки системы.',

      exit_title: 'Закрыть Core Optimizer?',
      exit_desc: 'Вы уверены, что хотите выйти из приложения?',
      exit_recycle_note: 'За этот сеанс в Корзину перемещено {n} объект(ов) ({size}). При желании проверьте их — чтобы реально освободить место на диске, можно очистить Корзину перед выходом.',
      exit_recycle_extra: 'Всего в Корзине Windows сейчас {bn} объект(ов) ({bsize}), включая более ранние файлы. Рекомендуем проверить перед очисткой.',
      exit_btn_open_bin: 'Открыть Корзину',
      exit_btn_empty: 'Очистить и выйти',

      loading: 'Загрузка...',
      err_request: 'Ошибка запроса. Попробуйте снова.',
      restored_orig_ok: 'Исходные настройки Windows восстановлены.',

      stutter_score: 'Стабильность журнала',
      stutter_events: 'Проверено событий',
      stutter_critical: 'Критические',
      stutter_warnings: 'Предупреждения',
      stutter_none: 'Сбоев и зависаний за этот период не обнаружено.',
      stutter_cause: 'Причина',
      stutter_fix: 'Рекомендуемое решение',
      stutter_btn_fix: 'Проверить и исправить',
      stutter_modal_fixes_title: 'Исправления в 1 клик',
      stutter_modal_apply: 'Применить выбранные',
      stutter_modal_applied: 'Применено ✓',
      stutter_resolved_badge: 'Решено ✓',
      stutter_tab_active: 'Активные проблемы ({n})',
      stutter_tab_resolved: 'Решённые ({n})',
      stutter_all_resolved: 'Все обнаруженные проблемы решены ✓',
      stutter_verdict_crit: 'Осталось критических проблем: {n}',
      stutter_verdict_warn: 'Осталось предупреждений: {n}',
      stutter_resolved_empty: 'Решённых проблем пока нет.',
      stutter_btn_reopen: 'Вернуть в активные',
      stutter_resolved_at: 'Решено: {ts}',
      stutter_modal_running: 'Применение...',
      stutter_modal_raw_log: 'Показать исходный журнал Windows ({n})',
      stutter_modal_done: 'Выполнено исправлений: {n}.',
      stutter_sev_crit: 'Критично',
      stutter_sev_warn: 'Предупреждение',
      stutter_sev_info: 'Инфо',
      stutter_24h: '24ч',
      stutter_72h: '72ч',
      stutter_7d: '7д',
      startup_search_ph: 'Поиск программ или задач автозагрузки...',
      startup_all: 'Все',
      startup_apps: 'Автозагрузка',
      startup_tasks: 'Планировщик задач',
      startup_high: 'Высокое влияние',
      startup_disabled: 'Отключено',
      startup_protected: 'Защита системы',
      startup_boot_title: 'Оценка влияния на время загрузки',
      startup_before: 'До оптимизации',
      startup_after: 'Текущая оценка',
      startup_saved: 'Экономия: {sec} с (быстрее на {pct}%)',
      startup_potential: 'Можно сэкономить ещё до {sec} с, отключив ресурсоёмкие элементы.',
      startup_locked: 'Защита системы',
      startup_uac_disable: 'Отключить (UAC)',
      startup_uac_enable: 'Включить (UAC)',
      startup_details_tip: 'Подробнее',
      thermal_cpu: 'Процессор (ЦП)',
      thermal_gpu: 'Видеокарта (ГП)',
      thermal_mobo: 'Материнская плата',
      thermal_live: 'Датчик',
      thermal_est: 'Оценка',
      thermal_cooling_title: 'Политика охлаждения Windows (SYSCOOLPOL)',
      thermal_cooling_sub: 'Кривые вентиляторов остаются под управлением BIOS. Режимы не меняют обороты вентиляторов.',
      thermal_active: 'Активное (по умолчанию)',
      thermal_passive: 'Пассивное (тише)',
      drv_title: 'Драйверы устройств',
      drv_open_official: 'Официальный сайт',
      drv_check_updates: 'Проверить обновления',
      drv_checking: 'Запрос к Windows Update…',
      drv_stat_outdated: 'Устаревшие / Обновл.',
      drv_stat_check: 'Рекомендуется проверить',
      drv_stat_ok: 'Актуальные',
      drv_current_lbl: 'Установлено',
      drv_latest_lbl: 'Последняя (Windows Update)',
      drv_latest_unchecked: 'Ещё не проверялось',
      drv_latest_uptodate: 'Актуально в Windows Update',
      drv_update_avail: 'Есть обновление',
      drv_wu_disclaimer: 'Windows Update опрашивается только по нажатию кнопки. Драйверы ГП первого дня могут появляться на сайте производителя раньше.',
      drv_copy_ver: 'Копировать',
      drv_copied: 'Скопировано: {v}',
      drv_checked_at: 'Проверено в {ts} (обновл.: {n})',
      drv_verify_vendor: 'Проверьте на сайте производителя',
      sys_title: 'Целостность системы Windows',
      sys_run_sfc: 'Проверка SFC только чтение (UAC)',
      bloat_title: 'Фоновая нагрузка и службы',
      bloat_services: 'Запущенные службы',
      bloat_defender: 'Windows Defender',
      bloat_on: 'Активен',
      bloat_off: 'Откл.',
      opt_title: 'Системные твики',
      opt_apply_all: 'Применить все рекомендуемые',
      opt_optimal: 'Оптимально',
      opt_preview: 'Предпросмотр',
      disk_drives: 'Диски',
      disk_smart: 'Здоровье SSD / диска (S.M.A.R.T.)',
      disk_heavy: 'Крупные системные потребители',
      disk_map: 'Карта папок',
      disk_up: 'Уровнем выше',
      specs_cpu: 'Процессор',
      specs_ram: 'Установленная ОЗУ',
      specs_gpu: 'Видеокарта',
      specs_mobo: 'Материнская плата',
      specs_bios: 'BIOS',
      specs_os: 'Операционная система',
      specs_sub: 'Аппаратные компоненты и сведения о платформе',
      specs_copy_btn: 'Копировать хар-ки',
      specs_copied: 'Характеристики оборудования скопированы в буфер обмена.',
      specs_top_ram: 'Процессы с наибольшим расходом ОЗУ',
      free_gb_unit: 'Свободно {free} ГБ / {total} ГБ',
      proc_count_unit: '{n} проц. • {mb} МБ',
      redacted_count: 'Скрыто: {n}',
      prof_gaming: 'Игра',
      prof_balanced: 'Баланс',
      prof_work: 'Работа',
      anom_captured_title: 'Зафиксировано в момент скачка',
      anom_live_cpu_title: 'Топ процессов по ЦП прямо сейчас',
      anom_live_ram_title: 'Топ процессов по ОЗУ прямо сейчас',
      anom_solutions_title: 'Рекомендуемые действия',
      anom_cpu_tip_1: 'Нажмите EcoQoS ниже, чтобы безопасно снизить приоритет ЦП фоновых процессов без закрытия программ (100% обратимо).',
      anom_cpu_tip_2: 'При запуске игр, компиляции, проверке Defender (MsMpEng.exe) или обновлении Windows кратковременные скачки до 100% нормальны.',
      anom_cpu_tip_3: 'Проверьте «Автозагрузку» или «Фоновую нагрузку», чтобы отключить ненужные тяжёлые программы.',
      anom_ram_tip_1: 'Закройте лишние вкладки браузера или ресурсоёмкие приложения из списка выше.',
      anom_ram_tip_2: 'Примените рекомендуемые исправления для безопасной разгрузки резервной памяти.',
      anom_btn_ecoqos: 'Ограничить фон (EcoQoS)',
      anom_btn_bloat: 'Открыть фоновую нагрузку',
      anom_btn_stutter: 'Открыть центр ошибок',
      anom_btn_fixes: 'Открыть рекомендуемые исправления',
      anom_no_culprits: 'Скачок быстро завершился — ниже показан текущий список процессов.',
      anom_ecoqos_done: 'Фоновые процессы безопасно ограничены с помощью EcoQoS.',
      anom_diag_title: "Диагностика и решение",
      anom_cooldown_note: "Повторы отключены на {min} мин, чтобы не мешать вам.",
      anom_tag_protected: "Защищён",
      anom_tag_throttled: "Ограничен ✓",
      anom_btn_throttle: "Ограничить",
      anom_btn_throttle_proc: "Ограничить {name} (EcoQoS)",
      anom_btn_lighten_bg: "Разгрузить фон ({app} защищён)",
      anom_btn_trim_ram: "Освободить фоновую ОЗУ",
      anom_btn_revert_eco: "Отменить EcoQoS",
      anom_btn_snooze: "Тишина 1 ч",
      anom_btn_startup: "Автозагрузка",
      anom_snoozed_toast: "Уведомления для {target} отключены на {min} мин.",
      anom_fix_throttled_ok: "{name} (проц.: {n}) переведён в режим эффективности — откат в 1 клик.",
      anom_fix_throttled_fail: "{name} уже завершён или требует прав администратора.",
      anom_fix_protected: "{name} — защищённая игра или системный процесс; ограничивать нельзя.",
      anom_fix_bg_none: "Дополнительных фоновых процессов для ограничения не найдено.",
      anom_fix_ram_ok: "Сжата память {n} фоновых процессов (~{mb} МБ освобождено).",
      anom_fix_ram_none: "Неактивных процессов для очистки памяти не найдено.",
      anom_fix_reverted: "EcoQoS отменён — {n} процессов возвращено к обычному приоритету.",
      anom_d_game_bg_why: "{bg} ({bgPct}%) нагружает ЦП в фоне во время игры в {app}. Это вероятная причина фризов.",
      anom_d_game_bg_s1: "Ограничьте {bg} через EcoQoS ниже — {app} останется нетронутым.",
      anom_d_game_bg_s2: "Закройте лишние вкладки, оверлеи или загрузки в {bg}.",
      anom_d_game_why: "Основную нагрузку создаёт сама игра {app} ({pct}%). Это нормально, тяжёлых фоновых процессов нет.",
      anom_d_game_s1: "{app} защищён и не ограничивается. Можно разгрузить мелкие фоновые приложения ниже.",
      anom_d_game_s2: "При фризах ограничьте FPS в игре (напр. fps_max) или снизьте тени и частицы.",
      anom_d_heavy_why: "{app} ({pct}%) выполняет тяжёлую задачу (рендер, компиляция). Высокая загрузка ЦП нормальна.",
      anom_d_heavy_s1: "Разгрузите фоновые приложения ниже, чтобы система оставалась отзывчивой, пока работает {app}.",
      anom_d_defender_why: "Windows Defender ({app}) выполняет проверку ({pct}%). Windows защищает его от ограничения.",
      anom_d_defender_s1: "Обычно длится 2–5 минут. Добавьте папку с играми в исключения Безопасности Windows.",
      anom_d_update_why: "Центр обновления Windows ({app}) устанавливает обновления в фоне ({pct}%).",
      anom_d_update_s1: "Дождитесь завершения и перезагрузите ПК, не закрывайте процесс принудительно.",
      anom_d_search_why: "Поиск Windows ({app}) индексирует файлы на диске ({pct}%).",
      anom_d_search_s1: "Индексация обычно завершается за пару минут сама.",
      anom_d_browser_why: "Браузер {app} ({pct}%) сильно нагружает ЦП (видео, тяжёлая вкладка или расширение).",
      anom_d_browser_s1: "Ограничьте {app} через EcoQoS ниже — вкладки останутся открытыми.",
      anom_d_browser_s2: "Поставьте видео на паузу или закройте лишние вкладки на время игры.",
      anom_d_launcher_why: "Лаунчер / оверлей {app} ({pct}%) активен в фоне (магазин, загрузка, оверлей).",
      anom_d_launcher_s1: "Ограничьте {app} через EcoQoS — игра продолжит работать нормально.",
      anom_d_launcher_s2: "Приостановите фоновые загрузки или отключите внутриигровой оверлей.",
      anom_d_cloud_why: "Облачная синхронизация {app} ({pct}%) загружает или индексирует файлы.",
      anom_d_cloud_s1: "Ограничьте {app} ниже или временно приостановите синхронизацию.",
      anom_d_voice_why: "Приложение связи / стрима {app} ({pct}%) нагружает ЦП (демонстрация экрана, запись).",
      anom_d_voice_s1: "{app} защищён, чтобы звук не прерывался. Отключите лишнюю трансляцию или оверлей.",
      anom_d_sys_why: "Системный процесс Windows {app} ({pct}%) обслуживает драйверы, звук или систему. Он защищён.",
      anom_d_sys_s1: "Проверьте Центр ошибок или перезагрузите ПК при долгой работе.",
      anom_d_app_why: "{app} ({pct}%) — главный источник текущей нагрузки на ЦП.",
      anom_d_app_s1: "Ограничьте {app} через EcoQoS без закрытия — откат в 1 клик.",
      anom_d_app_s2: "Отключите {app} в Автозагрузке, если программа не нужна постоянно.",
      anom_d_ram_why: "{app} потребляет больше всего памяти ({mb} МБ), загрузка ОЗУ достигла {pct}%.",
      anom_d_ram_s1: "Освободите фоновую ОЗУ ниже без закрытия открытых приложений.",
      anom_d_ram_s2: "Закройте лишние вкладки или тяжёлые программы, если ОЗУ выше 85%.",
      anom_d_clean_why: "Скачок уже прошёл — сейчас ни один процесс не перегружает ЦП.",
      anom_d_clean_s1: "Разгрузите фон для профилактики или откройте Центр ошибок.",
    },
    zh: {
      btn_scan: '扫描电脑',
      btn_scanning: '正在扫描...',
      btn_close: '关闭',
      btn_cancel: '取消',
      btn_done: '完成',
      btn_refresh: '刷新',
      btn_apply: '应用',
      btn_apply_selected: '应用所选',
      btn_approve_fix: '应用修复',
      btn_inspect: "查看并修复",
      btn_fix: '修复',
      btn_go_section: '前往相关页面',
      btn_review_apply: '查看并应用',
      btn_active_reconfig: '已启用 — 重新配置',
      btn_restore_original: '恢复初始设置',
      btn_restore: '恢复',
      btn_delete: '删除',
      btn_purge: '删除备份',
      btn_open_folder: '打开文件夹',
      btn_copy: '复制',
      btn_save_desktop: '保存到桌面',
      btn_export: '导出',
      btn_check: '检查',
      btn_enable: '启用',
      btn_disable: '禁用',
      btn_yes: '是',
      btn_no: '否',

      kpi_cpu: 'CPU 负载',
      kpi_ram: '内存 (RAM)',
      kpi_disk: 'C 盘可用空间',
      kpi_health: '系统健康度',
      kpi_live: '实时',
      kpi_in_use: '已使用',
      kpi_system_drive: '系统盘',
      status_scanning: '正在扫描...',
      scan_done_toast: '系统扫描完成 — 健康评分：{score}/100',
      scan_c_starting: '正在扫描 C 盘、缓存和 SSD 健康状态...',
      scan_c_done_toast: 'C 盘重新扫描完成 — 已刷新 {n} 项。',
      status_good: '健康',
      status_fair: '需要注意',
      status_poor: '建议处理',
      issues_found: '{n} 项可修复',
      no_issues: '暂无紧急问题',

      modes_title: '性能模式',
      modes_sub: '根据当前工作负载自动均衡系统资源，也可随时手动切换性能方案。',
      sf_title: '智能优化',
      sf_pill_on: '智能优化：开启',
      sf_pill_off: '智能优化：关闭',
      sf_sub: '根据当前运行应用与游戏的实时需求动态优化系统资源，结束后自动恢复默认状态，全程无感且安全。',
      sf_watching: '监测中',
      sf_active_app: '聚焦中：{app}',
      sf_off_badge: '已关闭',
      sf_configure: '配置',
      sf_revert_now: '立即恢复',
      sf_modal_title: '智能优化',
      sf_modal_sub: '按负载智能实时分配资源并自动恢复',
      sf_safety_note: '绝不修改电源计划、电压及 BIOS 风扇曲线，也不修改游戏进程（反作弊安全）。',
      sf_mode_label: '触发方式',
      sf_mode_sub: '检测到目标应用时自动应用，或仅弹出建议。',
      sf_mode_auto: '自动应用（推荐）',
      sf_mode_suggest: '仅提示建议',
      sf_autorevert_title: '退出时自动还原',
      sf_autorevert_sub: '应用关闭 12 秒后自动恢复桌面特效与后台优先级。',
      sf_custom_title: '自定义追踪应用 (.exe)',
      sf_custom_sub: '系统会自动识别游戏与高负载应用。您也可以在下方手动添加需要额外关注的可执行文件 (.exe)：',
      sf_custom_add: '添加',
      sf_saved_toast: '智能优化设置已更新。',
      mode_active_pill: '当前模式：{name}',
      home_issues_title: '系统扫描摘要',
      home_tools_title: '特色与快捷工具',
      badge_featured: '特色',
      hero_dns_title: '智能 DNS 与低延迟',
      hero_stutter_title: '卡顿与崩溃中心',
      btn_review_all: '查看全部',
      all_clear_msg: '6 项扫描区域均状态良好，无需紧急修复。',
      scan_pill_running: '扫描中 {pct}%',
      scan_pill_fixes: '6 项区域 • {n} 项可修复',
      scan_pill_clean: '6 项区域 • 全部正常',
      scan_live_intro: '正在检测 6 项系统区域（缓存冗余、启动负载与稳定性）：',
      scan_step_metrics: 'CPU、内存与磁盘健康',
      scan_step_junk: '临时文件与浏览器缓存',
      scan_step_dl: '旧下载文件与安装包',
      scan_step_dups: '磁盘与 SSD 空间',
      scan_step_security: 'Windows 安全状态',
      scan_step_startup: '启动项与开机负载',
      scan_step_bg: '后台服务与安全',
      scan_st_done: '已检查 ✓',
      scan_st_active: '扫描中...',
      scan_st_wait: '等待中',
      scan_audit_clean: '干净 ✓',
      scan_audit_none: '无 ✓',
      scan_audit_apps: '{n} 个应用',
      scan_audit_svcs: '{n} 项服务',
      scan_audit_def_on: 'Defender 已开启',
      scan_audit_def_off: 'Defender 已关闭',
      scan_fixable_heading: '可修复项 ({n})',
      qt_storage_sub: '临时文件与浏览器缓存',
      qt_dns_sub: '查找最快 DNS 并降低延迟',
      qt_startup_sub: '启动项与开机速度',
      qt_errors_sub: '排查卡顿与崩溃根源',

      nav_home: '概览',
      nav_cleanup: '存储空间',
      nav_dns: '智能 DNS',
      nav_errors: '错误中心',
      nav_backups: '备份与还原',
      nav_tools: '应用程序',
      nav_system: '系统',

      dns_title: '智能 DNS 与网络',
      dns_sub: '测量 DNS 域名解析速度（首次连接响应），并在自动备份后一键应用。',
      btn_dns_flush: '刷新 DNS 缓存',
      btn_dns_bench: '测试 DNS 速度',
      dns_list_title: 'DNS 服务商',
      dns_ready_pill: '就绪',
      dns_testing: '测速中...',
      dns_loading_title: '正在加载 DNS 列表并检测网络状态...',
      dns_loading_sub: '正在识别当前网卡并准备延迟测速。',
      dns_safe_note: '更改前会自动备份您当前的 DNS 设置。',
      btn_dns_revert_snap: '恢复先前的 DNS',
      btn_dns_revert_auto: '重置为自动获取 (DHCP)',
      dns_adapter: '当前网卡',
      dns_current: '当前 DNS',
      dns_mode: '配置方式',
      dns_dhcp: '自动 (DHCP)',
      dns_static: '手动 DNS',
      dns_fastest_pick: '当前网络最快的 DNS：{name}（{ms} ms）',
      dns_apply_fastest: '应用最快 DNS',
      dns_active_tag: '使用中',
      dns_btn_active: '已启用 ✓',
      dns_rank_best: '最快',
      dns_qual_excellent: '极佳',
      dns_qual_good: '良好',
      dns_qual_moderate: '一般',
      dns_qual_slow: '较慢',
      dns_qual_unreach: '无法连接',
      dns_qual_measuring: '测速中...',

      netq_title: '连接质量与低延迟模式',
      netq_sub: '与 DNS 独立 — 测量实时 ICMP 延迟、抖动与缓冲膨胀，并优化 Windows TCP/IP 数据包传输。',
      netq_ready_pill: '就绪',
      btn_netq_test: '运行质量测试',
      netq_servers_title: '按延迟排序的服务器',
      netq_tcp_title: 'Windows TCP/IP 低延迟模式',
      btn_netq_apply: '启用低延迟模式',
      btn_netq_revert: '恢复默认设置',
      netq_optimized: '低延迟已启用',
      netq_standard: 'Windows 默认',
      netq_ping: '平均延迟',
      netq_jitter: '抖动',
      netq_loss: '丢包率',
      netq_bloat: '缓冲膨胀',
      netq_no_test: '点击“运行质量测试”以测量延迟、抖动和丢包率。',

      cleanup_title: '存储与清理',
      cleanup_sub: '安全清理 C 盘临时文件和浏览器缓存并自动备份，绝不触碰个人文档。',
      btn_sel_all: '全选',
      btn_sel_none: '取消全选',
      btn_undo_last: '撤销上次清理',
      btn_scan_c: '重新扫描 C 盘',
      tab_cookies: '缓存与临时文件',
      tab_storage: '磁盘与 SSD 健康',
      tab_dups: '重复文件',
      tab_downloads: '旧下载文件',
      tab_devdisks: '开发缓存',
      cleanup_safe_note: '清理前会自动备份文件，可随时一键还原。',
      btn_undo: '撤销',
      btn_clean_now: '清理所选',
      btn_cleaning: '正在清理...',
      recycled_summary: '已将 {n} 个文件（{size}）移至回收站。',
      recycled_none: '所选文件无法移至回收站（可能正在使用或已删除）。',
      dup_safe_note: '所选副本将移至 Windows 回收站，而非永久删除。',
      btn_recycle_dups: '移至回收站',
      btn_dl_select_rec: '选择建议项',
      dl_safe_note: '所选文件将安全移至 Windows 回收站。',
      devdisks_title: '开发者与本地模型缓存（只读）',
      devdisks_sub: '查看 Ollama、HuggingFace、WSL2、npm 和 Docker 占用的空间。',
      selected_summary: '已选 {n} 项（{size}）',
      nothing_selected: '未选择任何项',
      empty_cleanup: '当前未检测到可清理的临时缓存。',
      empty_dups: 'C 盘未发现重复文件。',
      empty_downloads: '该时间范围内“下载”文件夹中未发现长期未打开的旧文件。',
      dl_filter_30: '30 天以上未打开',
      dl_filter_60: '60 天以上',
      dl_filter_14: '14 天以上',
      dl_filter_all: '全部文件',
      dl_stats_summary: '{n} 个文件 • {size}',
      ctx_show_location: '打开文件所在位置',
      ctx_copy_path: '复制文件路径',
      ctx_path_copied: '文件路径已复制到剪贴板。',
      ctx_recycle_one: '移至回收站',
      empty_devdisks: '未检测到大型开发者缓存。',
      cookie_warn_tag: '会退出网站登录',
      protected_tag: '受保护',

      backup_title: '备份与还原',
      backup_sub: '每次更改设置或执行清理时都会自动创建还原点。',
      btn_manual_snap: '创建备份',
      btn_recycle_bin: '回收站',
      value_ledger_title: '操作统计',
      val_freed: '已释放空间',
      val_modes: '已应用模式',
      val_startup: '启动项优化',
      val_snaps: '备份总数',
      snap_list_title: '设置快照',
      undo_list_title: '已清理文件备份',
      empty_snaps: '暂无设置快照。',
      empty_vault: '暂无已清理文件备份。',
      reverted_tag: '已还原',
      purged_tag: '已删除',

      tool_stutter: '错误中心',
      tool_startup: '启动应用',
      tool_uninstaller: '应用卸载器',
      tool_specs: '硬件信息',
      tool_thermal: '温度监控',
      tool_drv: '驱动程序',
      tool_sys: '系统完整性',
      tool_bloat: '后台负载',
      tool_opt: '系统微调',

      uninst_title: '应用卸载器',
      uninst_sub: '彻底卸载程序，扫描残留文件和注册表项，或强制移除顽固条目。',
      uninst_desktop: '桌面程序',
      uninst_store: 'Microsoft Store',
      uninst_search_ph: '输入关键词筛选程序...',
      uninst_col_name: '程序名称',
      uninst_col_size: '大小',
      uninst_col_date: '安装日期',
      uninst_footer_total: '共 {n} 个程序，总计 {size}',
      uninst_footer_hint: '右键或使用顶部按钮 • 双击即可卸载',
      uninst_empty: '未找到匹配的已安装应用程序。',
      uninst_btn_uninstall: '卸载',
      uninst_btn_force: '强制删除',
      uninst_btn_scan_lo: '扫描残留',
      uninst_btn_folder: '安装目录',
      uninst_btn_copy_reg: '复制注册表路径',
      uninst_reg_copied: '注册表路径已复制到剪贴板。',
      uninst_protected_badge: '系统 / 驱动',
      uninst_launching: '正在启动“{name}”的官方卸载程序，请等待完成...',
      uninst_scanning_force: '正在扫描“{name}”的安装目录、AppData 与注册表...',
      uninst_modal_post: '残留扫描 — {name}',
      uninst_modal_force: '强制删除 — {name}',
      uninst_perm_notice: '永久删除：所选文件夹、文件和注册表项将直接删除（不经过回收站且不备份）。',
      uninst_kill_procs: '结束程序目录中正在运行的进程：{procs}',
      uninst_rescan: '重新扫描残留',
      uninst_purge_btn: '永久删除所选项',
      uninst_purging: '正在永久删除...',
      uninst_no_leftovers: '未发现残留文件或注册表项，已彻底清理干净！',
      uninst_sel_summary: '已选 {n} 项（{fs} 个文件/文件夹，{reg} 项注册表）',
      uninst_none_selected: '请至少选择一项残留内容进行删除。',
      uninst_kind_folder: '文件夹',
      uninst_kind_file: '文件',
      uninst_kind_reg: '注册表',

      fix_modal_title: '查看并修复',
      dryrun_title: '确认模式更改',
      dryrun_sub: '请勾选要应用的设置。未勾选的项目不会被修改。',
      dryrun_optin_badge: '可选（默认未勾选）',
      dryrun_optimal_badge: '已是最佳状态',
      dryrun_will_change: '将更新',
      dryrun_meta_orig: '您的原始 Windows 设置会自动备份，随时可点击“恢复初始设置”一键还原。',
      dryrun_none_selected: '请至少选择一项要应用的设置。',
      dryrun_select_all: '全选',
      dryrun_select_safe: '仅选推荐项',
      dryrun_saved_note: '已恢复您上次在此模式下的选择。',

      explain_what: '这是什么？',
      explain_impact: '更改后会有什么影响？',
      explain_undo: '可以撤销吗？',

      diag_title: '诊断报告',
      diag_sub: '已脱敏的系统摘要（已移除用户名、IP 和 SID）。',
      diag_copied: '已复制到剪贴板。',

      settings_title: '设置',
      settings_sub: '外观、语言、启动行为与更新',
      set_theme_title: '外观主题',
      set_theme_sub: '选择深翠暗色（默认）、柔和暖米浅色或跟随 Windows。',
      set_lang_title: '界面语言',
      set_lang_sub: '默认自动跟随 Windows 系统语言，也可手动切换。',
      lang_auto: '自动（跟随 Windows）',
      theme_light: '浅色',
      theme_dark: '深色',
      theme_system: '跟随系统',
      set_guard_title: '实时异常警报',
      set_guard_sub: '当 CPU、内存或温度异常飙升时发出提醒。',
      guard_on: '已开启',
      guard_off: '已关闭',
      set_autostart_title: '随 Windows 启动（托盘）',
      set_autostart_sub: '登录时自动最小化至系统托盘（隐藏图标）运行。',
      autostart_on: '开启',
      autostart_off: '关闭',
      ecoqos_title: 'EcoQoS 后台限流',
      ecoqos_sub: '在游戏和工作模式下降低空闲后台/浏览器进程的 CPU 优先级。',
      set_update_title: '检查更新 (GitHub)',
      set_update_sub: '可选仓库地址（owner/repo），用于检查新版本。',
      set_diag_title: '诊断报告',
      set_diag_sub: '导出已隐藏隐私信息的系统摘要。',

      exit_title: '关闭 Core Optimizer？',
      exit_desc: '确定要退出应用程序吗？',
      exit_recycle_note: '本次清理已将 {n} 个项目（{size}）移至回收站。您可以先检查确认；若要真正释放磁盘空间，可在退出前一键清空回收站。',
      exit_recycle_extra: 'Windows 回收站目前共有 {bn} 个项目（{bsize}），包含您此前删除的文件。建议清空前先查看。',
      exit_btn_open_bin: '打开回收站',
      exit_btn_empty: '清空并退出',

      loading: '加载中...',
      err_request: '请求失败，请重试。',
      restored_orig_ok: '已恢复原始 Windows 设置。',

      stutter_score: '事件日志稳定性',
      stutter_events: '已检查事件',
      stutter_critical: '严重',
      stutter_warnings: '警告',
      stutter_none: '此时间段内未发现崩溃或卡死事件。',
      stutter_cause: '原因',
      stutter_fix: '建议方案',
      stutter_btn_fix: '查看并修复',
      stutter_modal_fixes_title: '一键修复选项',
      stutter_modal_apply: '应用所选修复',
      stutter_modal_applied: '已应用 ✓',
      stutter_resolved_badge: '已解决 ✓',
      stutter_tab_active: '待处理问题 ({n})',
      stutter_tab_resolved: '已解决 ({n})',
      stutter_all_resolved: '检测到的所有问题均已解决 ✓',
      stutter_verdict_crit: '剩余 {n} 个严重问题',
      stutter_verdict_warn: '剩余 {n} 个警告',
      stutter_resolved_empty: '暂无已解决的问题。',
      stutter_btn_reopen: '移回待处理',
      stutter_resolved_at: '解决时间：{ts}',
      stutter_modal_running: '正在应用...',
      stutter_modal_raw_log: '显示原始 Windows 事件日志 ({n})',
      stutter_modal_done: '已完成 {n} 项修复操作。',
      stutter_sev_crit: '严重',
      stutter_sev_warn: '警告',
      stutter_sev_info: '信息',
      stutter_24h: '24小时',
      stutter_72h: '72小时',
      stutter_7d: '7天',
      startup_search_ph: '搜索启动应用或计划任务...',
      startup_all: '全部',
      startup_apps: '启动项',
      startup_tasks: '计划任务',
      startup_high: '高影响',
      startup_disabled: '已禁用',
      startup_protected: '系统保护',
      startup_boot_title: '预估开机时间影响',
      startup_before: '优化前',
      startup_after: '当前预估',
      startup_saved: '已节省：{sec} 秒（提速 {pct}%）',
      startup_potential: '禁用高影响项还可再节省最多 {sec} 秒。',
      startup_locked: '系统保护',
      startup_uac_disable: '禁用 (UAC)',
      startup_uac_enable: '启用 (UAC)',
      startup_details_tip: '查看详情',
      thermal_cpu: '处理器 (CPU)',
      thermal_gpu: '显卡 (GPU)',
      thermal_mobo: '主板',
      thermal_live: '实时传感器',
      thermal_est: '估算值',
      thermal_cooling_title: 'Windows 散热策略 (SYSCOOLPOL)',
      thermal_cooling_sub: '主板风扇曲线始终由 BIOS 控制，性能模式不会更改您的风扇转速。',
      thermal_active: '主动散热（默认）',
      thermal_passive: '被动散热（静音）',
      drv_title: '设备驱动程序',
      drv_open_official: '官方网站',
      drv_check_updates: '检查更新',
      drv_checking: '正在查询 Windows 更新…',
      drv_stat_outdated: '过旧 / 有更新',
      drv_stat_check: '建议检查',
      drv_stat_ok: '最新',
      drv_current_lbl: '当前已安装',
      drv_latest_lbl: '最新（Windows 更新）',
      drv_latest_unchecked: '尚未检查',
      drv_latest_uptodate: 'Windows 更新已是最新',
      drv_update_avail: '有可用更新',
      drv_wu_disclaimer: '仅在您点击“检查更新”时查询 Windows 更新。首日显卡驱动可能会更早发布在厂商官网。',
      drv_copy_ver: '复制',
      drv_copied: '已复制：{v}',
      drv_checked_at: '{ts} 已检查（{n} 个更新）',
      drv_verify_vendor: '请到官网核对',
      sys_title: 'Windows 系统完整性',
      sys_run_sfc: '运行只读 SFC 检查 (UAC)',
      bloat_title: '后台负载与服务',
      bloat_services: '运行中服务',
      bloat_defender: 'Windows Defender',
      bloat_on: '运行中',
      bloat_off: '已关闭',
      opt_title: '系统微调',
      opt_apply_all: '应用全部推荐项',
      opt_optimal: '最佳状态',
      opt_preview: '预览',
      disk_drives: '驱动器',
      disk_smart: 'SSD / 磁盘健康 (S.M.A.R.T.)',
      disk_heavy: '系统大空间占用',
      disk_map: '文件夹空间分布',
      disk_up: '返回上一级',
      specs_cpu: '处理器',
      specs_ram: '已安装内存 (RAM)',
      specs_gpu: '显卡',
      specs_mobo: '主板',
      specs_bios: 'BIOS',
      specs_os: '操作系统',
      specs_sub: '硬件组件与平台概览',
      specs_copy_btn: '复制配置',
      specs_copied: '硬件配置已复制到剪贴板。',
      specs_top_ram: '内存占用最高进程',
      free_gb_unit: '可用 {free} GB / 共 {total} GB',
      proc_count_unit: '{n} 个进程 • {mb} MB',
      redacted_count: '已隐藏 {n} 项',
      prof_gaming: '游戏',
      prof_balanced: '平衡',
      prof_work: '工作',
      anom_captured_title: '飙升瞬间捕获记录',
      anom_live_cpu_title: '当前实时 CPU 占用最高进程',
      anom_live_ram_title: '当前实时内存占用最高进程',
      anom_solutions_title: '建议操作',
      anom_cpu_tip_1: '使用下方 EcoQoS 可在不关闭程序的情况下安全降低后台辅助/浏览器进程的 CPU 优先级（100% 可恢复）。',
      anom_cpu_tip_2: '启动游戏、编译代码、Defender 扫描 (MsMpEng.exe) 或 Windows 更新时短暂达到 100% 属正常现象。',
      anom_cpu_tip_3: '可前往“启动应用”或“后台负载”关闭不需要常驻后台的高占用程序。',
      anom_ram_tip_1: '关闭上方显示的闲置浏览器标签页或高内存占用应用。',
      anom_ram_tip_2: '应用“推荐修复”以安全释放备用与后台内存。',
      anom_btn_ecoqos: '限制后台进程 (EcoQoS)',
      anom_btn_bloat: '打开后台负载',
      anom_btn_stutter: '打开错误中心',
      anom_btn_fixes: '打开推荐修复',
      anom_no_culprits: '峰值已快速回落 — 下方显示当前实时进程列表。',
      anom_ecoqos_done: '已通过 EcoQoS 安全限制后台进程。',
      anom_diag_title: "诊断与解决方案",
      anom_cooldown_note: "已自动静音 {min} 分钟，避免反复弹窗打扰。",
      anom_tag_protected: "受保护",
      anom_tag_throttled: "已限制 ✓",
      anom_btn_throttle: "限制",
      anom_btn_throttle_proc: "限制 {name} (EcoQoS)",
      anom_btn_lighten_bg: "减轻后台负载（保护 {app}）",
      anom_btn_trim_ram: "释放后台内存",
      anom_btn_revert_eco: "撤销 EcoQoS",
      anom_btn_snooze: "静音 1 小时",
      anom_btn_startup: "启动应用",
      anom_snoozed_toast: "已将 {target} 的提醒静音 {min} 分钟。",
      anom_fix_throttled_ok: "已将 {name}（{n} 个进程）设为效率模式 — 支持一键还原。",
      anom_fix_throttled_fail: "{name} 已退出或需要管理员权限。",
      anom_fix_protected: "{name} 是受保护的游戏或系统进程，无法限制。",
      anom_fix_bg_none: "暂无需要额外限制的后台辅助进程。",
      anom_fix_ram_ok: "已整理 {n} 个后台进程（约释放 {mb} MB 内存）。",
      anom_fix_ram_none: "暂无需要整理内存的空闲后台进程。",
      anom_fix_reverted: "已撤销 EcoQoS — {n} 个进程恢复正常优先级。",
      anom_d_game_bg_why: "在运行 {app} 时，后台 {bg}（{bgPct}%）占用了大量 CPU，这很可能是卡顿原因。",
      anom_d_game_bg_s1: "点击下方使用 EcoQoS 限制 {bg} — 不会影响 {app}。",
      anom_d_game_bg_s2: "游戏时请关闭 {bg} 中闲置的标签页、覆盖层或后台下载。",
      anom_d_game_why: "当前高 CPU 占用主要来自您正在游玩的游戏 {app}（{pct}%），属正常现象，未发现高占用后台进程。",
      anom_d_game_s1: "{app} 受保护不会被限制；您仍可在下方减轻其他后台负载以稳定帧率。",
      anom_d_game_s2: "如仍觉卡顿，请在游戏内限制帧率（如 fps_max）或调低阴影/粒子等高 CPU 选项。",
      anom_d_heavy_why: "{app}（{pct}%）正在执行高负载任务（渲染、编译或转码），完成前 CPU 偏高属正常。",
      anom_d_heavy_s1: "可在下方减轻后台辅助进程，在 {app} 运行期间保持系统响应流畅。",
      anom_d_defender_why: "Windows Defender（{app}）正在进行安全扫描（{pct}%），系统禁止外部限制。",
      anom_d_defender_s1: "通常 2–5 分钟完成；可将游戏目录添加到 Windows 安全中心排除项。",
      anom_d_update_why: "Windows 更新（{app}）正在后台安装或完成更新（{pct}%）。",
      anom_d_update_s1: "请等待更新完成并在方便时重启，切勿强制结束。",
      anom_d_search_why: "Windows 搜索（{app}）正在为磁盘文件建立索引（{pct}%）。",
      anom_d_search_s1: "通常几分钟内会自动回落，无需手动干预。",
      anom_d_browser_why: "浏览器 {app}（{pct}%）占用较高 CPU，通常由视频播放、重型标签页或扩展引起。",
      anom_d_browser_s1: "点击下方通过 EcoQoS 限制 {app}（不会关闭已打开标签页，可一键还原）。",
      anom_d_browser_s2: "游戏时建议暂停后台视频或关闭闲置标签页。",
      anom_d_launcher_why: "游戏启动器/覆盖层 {app}（{pct}%）正在后台运行（商店页、更新或覆盖层）。",
      anom_d_launcher_s1: "使用 EcoQoS 限制 {app}，游戏将正常运行不受影响。",
      anom_d_launcher_s2: "如仍卡顿，请暂停后台下载或关闭游戏内覆盖层。",
      anom_d_cloud_why: "云同步 {app}（{pct}%）正在后台上传或索引文件。",
      anom_d_cloud_s1: "可在下方限制 {app} 或在游戏时暂停同步。",
      anom_d_voice_why: "语音/直播应用 {app}（{pct}%）占用较多 CPU（屏幕共享、录制或降噪）。",
      anom_d_voice_s1: "{app} 受保护以免中断语音/直播。如不需要可关闭屏幕共享或覆盖层。",
      anom_d_sys_why: "Windows 核心进程 {app}（{pct}%）正在处理驱动、音频或系统维护，受系统保护。",
      anom_d_sys_s1: "请打开错误中心检查重复的驱动/服务错误，或长时间运行后重启电脑。",
      anom_d_app_why: "{app}（{pct}%）是目前导致 CPU 负载过高的主要进程。",
      anom_d_app_s1: "点击下方在不关闭的情况下将 {app} 设为 EcoQoS 效率模式（可一键还原）。",
      anom_d_app_s2: "如无需自启动，可在“启动应用”中禁用 {app}。",
      anom_d_ram_why: "{app} 当前占用内存最多（{mb} MB），总内存已达 {pct}%。",
      anom_d_ram_s1: "点击下方在不关闭应用的前提下安全释放空闲后台内存。",
      anom_d_ram_s2: "如内存持续高于 85%，请关闭闲置标签页或大型程序。",
      anom_d_clean_why: "峰值已回落 — 当前没有单个进程持续占满 CPU。",
      anom_d_clean_s1: "可预先减轻后台负载，或打开错误中心查看驱动与服务日志。",
    },
  };
  if (window.__I18N_EXTRA && typeof window.__I18N_EXTRA === 'object') {
    Object.assign(I18N, window.__I18N_EXTRA);
  }

  // ==================== APP STATE ====================
  const state = {
    lang: 'en',
    langPref: 'auto',
    colorScheme: 'light',
    capsulePrefs: {},
    activeNav: 'home',
    activeCleanTab: 'cookies',
    activeTool: 'uninstaller',
    activeCapsuleId: '',
    lastCapsuleSummary: '',
    originalBaseline: null,
    capsules: [],
    metrics: [],
    specs: null,
    topRam: [],
    scan: null,
    isScanning: false,
    scanPct: 0,
    scanMsg: '',
    scanPath: '',
    localScanActive: false,
    fastScanTimer: null,
    cleanupItems: [],
    selectedCleanupIds: new Set(),
    selectedDupKeys: new Set(),
    selectedDownloadIds: new Set(),
    backups: { snapshots: [], cleanup_backups: [], recycle_logs: [], value_summary: {} },
    guardEnabled: true,
    anomalies: [],
    ecoqos: null,
    autoCapsule: null,
    customApps: [],
    stutterTab: 'active',
    resolvedIncidents: [],
    dnsStatus: null,
    dnsBench: null,
    netQuality: null,
    downloads: null,
    dlMinDays: 30,
    devDisks: null,
    storageRadar: null,
    stutterHours: 168,
    startupFilter: 'all',
    startupSearch: '',
    uninstSource: 'desktop',
    uninstSearch: '',
    uninstSort: 'name',
    uninstSortDir: 'asc',
    uninstSelectedId: '',
    uninstModalCtx: null,
    optProfile: 'balanced',
    toolsCache: {},
    pendingDryRunCapsuleId: '',
    pendingFixPlans: [],
    diagMarkdown: '',
    lifecycle: null,
  };

  function t(key, vars = null) {
    const dict = I18N[state.lang] || I18N.en;
    let out = dict[key] ?? I18N.en[key] ?? key;
    if (vars) {
      for (const [k, v] of Object.entries(vars)) {
        out = out.replaceAll(`{${k}}`, String(v));
      }
    }
    return out;
  }

  function esc(str) {
    return String(str ?? '')
      .replaceAll('&', '&amp;')
      .replaceAll('<', '&lt;')
      .replaceAll('>', '&gt;')
      .replaceAll('"', '&quot;')
      .replaceAll("'", '&#39;');
  }

  function formatBytes(bytes) {
    const b = Number(bytes) || 0;
    if (b < 1024) return `${b} B`;
    const kb = b / 1024;
    if (kb < 1024) return `${kb.toFixed(1)} KB`;
    const mb = kb / 1024;
    if (mb < 1024) return `${mb.toFixed(1)} MB`;
    return `${(mb / 1024).toFixed(2)} GB`;
  }

  async function api(path, opts = {}) {
    const sep = path.includes('?') ? '&' : '?';
    const url = TOKEN ? `${path}${sep}token=${encodeURIComponent(TOKEN)}` : path;
    const headers = Object.assign({}, opts.headers || {});
    if (TOKEN) headers['X-CoreOptimizer-Token'] = TOKEN;
    let body = opts.body;
    if (body && typeof body === 'object' && !(body instanceof FormData)) {
      headers['Content-Type'] = 'application/json';
      body = JSON.stringify(body);
    }
    const resp = await fetch(url, {
      method: opts.method || 'GET',
      headers,
      body,
      cache: 'no-store',
    });
    if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
    return resp.json();
  }

  function hydrateIcons(root = document) {
    if (window.CoreIcons && typeof window.CoreIcons.hydrateIcons === 'function') {
      window.CoreIcons.hydrateIcons(root);
    } else if (typeof window.hydrateIcons === 'function') {
      window.hydrateIcons(root);
    }
  }

  function toast(msg, tone = 'ok') {
    const stack = $('toastStack');
    if (!stack || !msg) return;
    for (const child of Array.from(stack.children)) {
      if (child.textContent === msg) child.remove();
    }
    while (stack.children.length >= 3) {
      stack.firstElementChild.remove();
    }
    const el = document.createElement('div');
    el.className = `toast ${tone}`;
    el.textContent = msg;
    const removeEl = () => {
      el.remove();
      if (stack.children.length === 0 && typeof stack.hidePopover === 'function') {
        try { stack.hidePopover(); } catch (_) {}
      }
    };
    el.addEventListener('click', removeEl);
    stack.appendChild(el);
    if (typeof stack.showPopover === 'function') {
      try {
        if (stack.matches(':popover-open')) stack.hidePopover();
        stack.showPopover();
      } catch (_) {}
    }
    setTimeout(removeEl, 4200);
  }

  // ==================== DIALOG HELPERS (modern-web-guidance: dialog) ====================
  const SUPPORTS_CLOSEDBY = typeof HTMLDialogElement !== 'undefined' && 'closedBy' in HTMLDialogElement.prototype;

  function setupDialog(dlg, onClose) {
    if (!dlg) return;
    dlg.addEventListener('close', () => {
      const rv = dlg.returnValue;
      dlg.returnValue = '';
      if (typeof onClose === 'function') onClose(rv);
    });
    if (!SUPPORTS_CLOSEDBY && dlg.getAttribute('closedby') === 'any') {
      let downOutside = false;
      dlg.addEventListener('pointerdown', (e) => {
        if (e.target !== dlg) { downOutside = false; return; }
        const r = dlg.getBoundingClientRect();
        downOutside = e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
      });
      dlg.addEventListener('pointerup', (e) => {
        if (!downOutside || e.target !== dlg) return;
        downOutside = false;
        const r = dlg.getBoundingClientRect();
        const upOutside = e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
        if (upOutside) dlg.close('');
      });
    }
  }

  function showModalSafe(dlg) {
    if (!dlg) return;
    if (!dlg.open) dlg.showModal();
  }

  // ==================== COLOR SCHEME (Server-persisted in settings.json + meta) ====================
  function getInitialSchemeFromMeta() {
    const meta = document.querySelector('meta[name="color-scheme"]');
    const v = meta ? (meta.getAttribute('content') || meta.content || '') : '';
    if (v === 'light' || v === 'light dark' || v === 'dark') return v;
    return 'dark';
  }

  function applyColorScheme(scheme, persist = false) {
    const valid = scheme === 'light' || scheme === 'light dark' ? scheme : 'dark';
    state.colorScheme = valid;
    const meta = document.querySelector('meta[name="color-scheme"]');
    if (meta) {
      meta.content = valid;
      meta.setAttribute('content', valid);
    }
    document.querySelectorAll('#colorSchemeSwitch .seg-btn').forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.scheme === valid);
    });
    if (persist) {
      api('/api/theme', { method: 'POST', body: { color_scheme: valid } }).catch(() => {});
    }
  }

  // ==================== I18N APPLICATION ====================
  const SUPPORTED_LANGS = new Set(['en', 'tr', 'fr', 'ru', 'zh', 'ja', 'es', 'de', 'pt', 'ko', 'it']);

  function applyI18n() {
    document.documentElement.lang = state.lang;
    document.querySelectorAll('[data-i18n]').forEach((el) => {
      const k = el.getAttribute('data-i18n');
      if (k) el.textContent = t(k);
    });
    const langSel = $('settingsLangSelect');
    if (langSel) {
      const targetVal = state.langPref || state.lang;
      if (langSel.value !== targetVal) langSel.value = targetVal;
    }
    updateGuardButton();
  }

  async function switchLanguage(lang) {
    if (lang !== 'auto' && !SUPPORTED_LANGS.has(lang)) return;
    try {
      const res = await api('/api/language', { method: 'POST', body: { lang } });
      state.lang = SUPPORTED_LANGS.has(res.lang) ? res.lang : state.lang;
      state.langPref = res.lang_pref || lang;
      if (Array.isArray(res.capsules)) state.capsules = res.capsules;
      if (Array.isArray(res.cleanup_items)) {
        state.cleanupItems = res.cleanup_items;
        syncDefaultCleanupSelection();
      }
      if (res.backups) state.backups = res.backups;
      state.scan = res.scan ?? null;
      state.isScanning = Boolean(res.is_scanning);
      state.scanMsg = res.scan_msg || '';
      state.originalBaseline = res.original_baseline || null;

      // Invalidate cached sub-views so zero stale-language strings survive
      state.dnsStatus = null;
      state.dnsBench = null;
      state.netQuality = null;
      state.downloads = null;
      state.devDisks = null;
      state.storageRadar = null;
      state.toolsCache = {};

      applyI18n();
      renderHome();
      renderCleanupList();
      renderBackups();
      pollLive();
      await refreshActiveViewAfterLangOrNav(true);
    } catch (_) {
      toast(t('err_request'), 'bad');
    }
  }

  // ==================== NAVIGATION ====================
  const APPS_TOOLS = new Set(['uninstaller', 'startup', 'bloat']);
  const SYSTEM_TOOLS = new Set(['specs', 'thermal', 'drivers', 'integrity', 'optimizer']);

  function toolToSidebarNav(tool) {
    if (tool === 'stutter') return 'errors';
    if (SYSTEM_TOOLS.has(tool)) return 'system';
    return 'apps';
  }

  function syncToolsSubTabsForGroup(group) {
    const bar = $('toolsSubTabs');
    if (!bar) return;
    if (group === 'errors') {
      bar.classList.add('hidden');
      return;
    }
    bar.classList.remove('hidden');
    bar.querySelectorAll('.tab-btn').forEach((b) => {
      const belongs = b.dataset.group === group;
      b.classList.toggle('hidden', !belongs);
      b.classList.toggle('active', belongs && b.dataset.tool === state.activeTool);
    });
  }

  function navigateTo(nav, subTool = null) {
    let resolvedNav = nav;
    if (nav === 'tools') {
      resolvedNav = subTool ? toolToSidebarNav(subTool) : 'apps';
    }
    let viewId = resolvedNav;
    if (resolvedNav === 'errors') {
      viewId = 'tools';
      state.activeTool = 'stutter';
    } else if (resolvedNav === 'apps') {
      viewId = 'tools';
      state.activeTool = (subTool && APPS_TOOLS.has(subTool))
        ? subTool
        : (APPS_TOOLS.has(state.activeTool) ? state.activeTool : 'uninstaller');
      if (!subTool) state.activeTool = 'uninstaller';
    } else if (resolvedNav === 'system') {
      viewId = 'tools';
      state.activeTool = (subTool && SYSTEM_TOOLS.has(subTool))
        ? subTool
        : (SYSTEM_TOOLS.has(state.activeTool) ? state.activeTool : 'specs');
    }
    state.activeNav = resolvedNav;

    document.querySelectorAll('.page-view').forEach((v) => {
      v.classList.toggle('active', v.dataset.view === viewId);
    });
    document.querySelectorAll('.side-nav .nav-btn').forEach((b) => {
      b.classList.toggle('active', b.dataset.nav === resolvedNav);
    });
    if (viewId === 'tools') {
      syncToolsSubTabsForGroup(resolvedNav);
    }
    const stage = $('mainStage');
    if (stage) stage.scrollTop = 0;

    refreshActiveViewAfterLangOrNav(false);
  }

  async function refreshActiveViewAfterLangOrNav(force) {
    if (state.activeNav === 'dns') {
      if (force || !state.dnsStatus) await loadDnsStatus();
      else renderDnsView();
    } else if (state.activeNav === 'cleanup') {
      renderCleanupTab(state.activeCleanTab, force);
    } else if (state.activeNav === 'backups') {
      if (force) {
        try { state.backups = await api('/api/backups'); } catch (_) {}
      }
      renderBackups();
    } else if (state.activeNav === 'apps' || state.activeNav === 'system' || state.activeNav === 'errors') {
      await loadToolView(state.activeTool, force);
    }
  }

  // ==================== HOME OVERVIEW (ZERO-SCROLL) ====================
  function ratioTone(r) {
    const v = Number(r) || 0;
    if (v >= 0.88) return 'is-bad';
    if (v >= 0.70) return 'is-warn';
    return 'is-good';
  }

  function applyMetricTile(valId, subId, barId, metric, fallbackSub) {
    if (!metric) return;
    const valEl = $(valId);
    const subEl = $(subId);
    const barEl = $(barId);
    const tone = ratioTone(metric.ratio);
    if (valEl) {
      valEl.textContent = metric.value || '—';
      valEl.className = `stat-value ${tone}`;
    }
    if (subEl) subEl.textContent = metric.subtitle || fallbackSub;
    if (barEl) {
      const pct = Math.min(100, Math.max(2, Math.round((Number(metric.ratio) || 0) * 100)));
      barEl.style.width = `${pct}%`;
      barEl.className = `kpi-meter-fill ${tone}`;
    }
  }

  function renderMetrics() {
    const map = {};
    for (const m of state.metrics || []) {
      map[String(m.key || '').toLowerCase()] = m;
    }

    applyMetricTile('kpiCpuVal', 'kpiCpuSub', 'kpiCpuBar', map.cpu, t('kpi_live'));
    applyMetricTile('kpiRamVal', 'kpiRamSub', 'kpiRamBar', map.ram, t('kpi_in_use'));
    applyMetricTile('kpiDiskVal', 'kpiDiskSub', 'kpiDiskBar', map.disk, t('kpi_system_drive'));

    const hVal = $('kpiHealthVal');
    const hSub = $('kpiHealthSub');
    const hBar = $('kpiHealthBar');
    if (hVal && hSub) {
      if (state.scan && typeof state.scan.health_score === 'number') {
        const sc = state.scan.health_score;
        const hState = sc >= 85 ? 'good' : sc >= 65 ? 'warn' : 'bad';
        document.documentElement.dataset.healthState = hState;
        hVal.textContent = `${sc} / 100`;
        hVal.className = `stat-value is-${hState}`;
        if (hBar) {
          hBar.style.width = `${Math.min(100, Math.max(4, sc))}%`;
          hBar.className = `kpi-meter-fill is-${hState}`;
        }
        const pending = (state.scan.findings || []).filter((f) => !f.applied && f.action_type !== 'none').length;
        hSub.textContent = pending > 0 ? t('issues_found', { n: pending }) : t('no_issues');
      } else {
        delete document.documentElement.dataset.healthState;
        hVal.textContent = state.isScanning ? `${state.scanPct || 10}%` : '—';
        hVal.className = 'stat-value';
        if (hBar) {
          hBar.style.width = `${state.isScanning ? Math.max(8, state.scanPct || 10) : 0}%`;
          hBar.className = 'kpi-meter-fill';
        }
        hSub.textContent = state.isScanning ? t('status_scanning') : t('kpi_live');
      }
    }

    const scanInline = $('scanInlineStatus');
    const scanBtn = $('quickScanBtn');
    if (scanInline) {
      scanInline.classList.add('hidden');
    }
    if (scanBtn) {
      scanBtn.disabled = state.isScanning;
      scanBtn.classList.toggle('is-spinning', state.isScanning);
    }
    if (!state.localScanActive) {
      updateGlobalScanBar(state.isScanning, state.scanPct, state.scanMsg || t('status_scanning'), state.scanPath || '');
    }
  }

  let hideScanBarTimer = null;
  function updateGlobalScanBar(visible, pct, label, pathTxt = '') {
    const bar = $('globalScanBar');
    if (!bar) return;
    if (hideScanBarTimer) { clearTimeout(hideScanBarTimer); hideScanBarTimer = null; }
    if (!visible) {
      bar.classList.add('hidden');
      return;
    }
    const clamped = Math.min(100, Math.max(4, Math.round(Number(pct) || 0)));
    bar.classList.remove('hidden');
    if ($('globalScanLabel')) $('globalScanLabel').textContent = label || t('status_scanning');
    if ($('globalScanPath')) $('globalScanPath').textContent = pathTxt || '';
    if ($('globalScanPct')) $('globalScanPct').textContent = `${clamped}%`;
    if ($('globalScanFill')) $('globalScanFill').style.width = `${clamped}%`;
  }

  function finishGlobalScanBar(label) {
    updateGlobalScanBar(true, 100, label, '');
    hideScanBarTimer = setTimeout(() => {
      if (!state.isScanning && !state.localScanActive) {
        updateGlobalScanBar(false, 0, '', '');
      }
    }, 900);
  }

  function ensureFastScanPolling() {
    if (state.fastScanTimer) return;
    state.fastScanTimer = setInterval(async () => {
      await pollLive();
      if (!state.isScanning) {
        clearInterval(state.fastScanTimer);
        state.fastScanTimer = null;
      }
    }, 350);
  }

  function renderRestoreOriginalVisibility() {
    const hasOrig = Boolean(state.originalBaseline && state.originalBaseline.active);
    const btnHome = $('restoreOriginalBtn');
    const btnBak = $('backupsRestoreOrigBtn');
    if (btnHome) btnHome.classList.toggle('hidden', !hasOrig);
    if (btnBak) btnBak.classList.toggle('hidden', !hasOrig);

    const badge = $('activeModeBadge');
    if (badge) {
      const acOn = Boolean(state.autoCapsule && state.autoCapsule.enabled);
      const cap = (state.capsules || []).find((c) => c.capsule_id === state.activeCapsuleId);
      if (!acOn && cap && state.activeCapsuleId) {
        badge.textContent = t('mode_active_pill', { name: cap.title });
        badge.className = 'badge-pill blue';
      } else {
        badge.className = 'badge-pill hidden';
      }
    }
    const deltaCard = $('capsuleDeltaCard');
    if (deltaCard) {
      if (state.activeCapsuleId && state.lastCapsuleSummary) {
        deltaCard.innerHTML = `
          <span><strong>${esc(state.lastCapsuleSummary)}</strong></span>
          ${hasOrig ? `<button type="button" class="btn-outline-warn sm" id="deltaRestoreOrigBtn">${esc(t('btn_restore_original'))}</button>` : ''}`;
        deltaCard.classList.remove('hidden');
        const rb = $('deltaRestoreOrigBtn');
        if (rb) rb.addEventListener('click', restoreOriginalBaseline);
      } else if (!state.activeCapsuleId) {
        deltaCard.classList.add('hidden');
      }
    }
  }

  function renderSmartFocus() {
    const toggleBtn = $('smartFocusToggleBtn');
    const toggleLbl = $('smartFocusToggleLabel');
    const cfgBtn = $('smartFocusConfigBtn');
    const revertBtn = $('smartFocusRevertBtn');
    if (!toggleBtn) return;
    const ac = state.autoCapsule || { enabled: false, mode: 'auto', revert_enabled: true };
    const isOn = Boolean(ac.enabled);
    const hasActiveTrigger = Boolean(ac.active_snapshot_id && ac.trigger_app);
    const labelText = hasActiveTrigger
      ? t('sf_active_app', { app: ac.trigger_app })
      : isOn ? t('sf_pill_on') : t('sf_pill_off');
    if (toggleLbl) {
      toggleLbl.textContent = labelText;
    } else {
      toggleBtn.textContent = labelText;
    }
    toggleBtn.className = (isOn || hasActiveTrigger) ? 'btn-tonal sm' : 'btn-secondary sm';
    toggleBtn.title = t('sf_sub');
    if (cfgBtn) {
      cfgBtn.title = t('sf_configure');
      cfgBtn.setAttribute('aria-label', t('sf_configure'));
    }
    if (revertBtn) revertBtn.classList.toggle('hidden', !hasActiveTrigger);
    renderRestoreOriginalVisibility();
  }

  function renderSmartFocusCustomApps() {
    const list = $('sfCustomAppsList');
    if (!list) return;
    const apps = state.customApps || [];
    list.innerHTML = apps.map((a) => `
      <span class="sf-chip">
        <span>${esc(a)}</span>
        <button type="button" data-sf-rm="${esc(a)}" aria-label="Remove">×</button>
      </span>`).join('');
    list.querySelectorAll('[data-sf-rm]').forEach((b) => {
      b.addEventListener('click', async () => {
        const next = (state.customApps || []).filter((x) => x !== b.dataset.sfRm);
        try {
          const res = await api('/api/apps/custom', { method: 'POST', body: { apps: next } });
          state.customApps = res.custom_apps || next;
          renderSmartFocusCustomApps();
          toast(t('sf_saved_toast'), 'ok');
        } catch (_) { toast(t('err_request'), 'bad'); }
      });
    });
  }

  function openSmartFocusModal() {
    const dlg = $('smartFocusModal');
    if (!dlg) return;
    const ac = state.autoCapsule || { enabled: true, mode: 'auto', revert_enabled: true };
    if ($('sfModeSelect')) $('sfModeSelect').value = ac.mode === 'suggest' ? 'suggest' : 'auto';
    if ($('sfAutoRevertChk')) $('sfAutoRevertChk').checked = ac.revert_enabled !== false;
    if ($('sfModalBadge')) $('sfModalBadge').textContent = ac.enabled ? t('guard_on') : t('guard_off');
    renderSmartFocusCustomApps();
    showModalSafe(dlg);
  }

  function renderModes() {
    renderSmartFocus();
    const wrap = $('capsuleCardsList');
    if (!wrap) return;
    const iconFor = { gaming: 'gamepad', balanced: 'leaf', work: 'laptop' };
    wrap.innerHTML = (state.capsules || []).map((c) => {
      const active = state.activeCapsuleId === c.capsule_id;
      const ico = iconFor[c.capsule_id] || 'sliders';
      const bullets = (c.highlights || []).slice(0, 2).map((h) => `<li>${esc(h)}</li>`).join('');
      return `
        <article class="mode-card ${active ? 'is-active' : ''}">
          <div>
            <div class="mode-card-head">
              <div class="mode-title-wrap">
                <span class="mode-ico"><i data-ci="${ico}"></i></span>
                <span>${esc(c.title)}</span>
              </div>
              ${active ? `<span class="badge-pill ok">${esc(t('dns_active_tag'))}</span>` : ''}
            </div>
            <p class="mode-desc" style="margin-top:6px;">${esc(c.subtitle)}</p>
            ${bullets ? `<ul class="mode-bullets" style="margin-top:8px;">${bullets}</ul>` : ''}
          </div>
          <div class="mode-actions">
            <button type="button" class="${active ? 'btn-tonal' : 'btn-secondary'}" data-mode-id="${esc(c.capsule_id)}">
              ${esc(active ? t('btn_active_reconfig') : t('btn_review_apply'))}
            </button>
          </div>
        </article>`;
    }).join('');
    hydrateIcons(wrap);
    wrap.querySelectorAll('[data-mode-id]').forEach((btn) => {
      btn.addEventListener('click', () => openModeConfirmModal(btn.dataset.modeId));
    });
    renderRestoreOriginalVisibility();
  }

  function renderFindings() {
    const list = $('hubFindingsList');
    const pill = $('homeScanSummaryPill');
    const reviewBtn = $('openAiPlanBtn');
    if (!list) return;

    // 1. Live Step-by-Step Transparency while scanning (answers: "What is it scanning right now?")
    if (state.isScanning || !state.scan) {
      const pct = Math.max(0, Math.min(100, Math.round(Number(state.scanPct) || 0)));
      if (pill) {
        pill.textContent = t('scan_pill_running', { pct });
        pill.className = 'badge-pill blue';
      }
      if (reviewBtn) reviewBtn.classList.add('hidden');

      const steps = [
        { min: 10, next: 28, label: t('scan_step_metrics') },
        { min: 28, next: 45, label: t('scan_step_junk') },
        { min: 45, next: 65, label: t('scan_step_dl') },
        { min: 65, next: 80, label: t('scan_step_startup') },
        { min: 80, next: 90, label: t('scan_step_bg') },
        { min: 90, next: 101, label: t('scan_step_security') },
      ];
      const rows = steps.map((st, idx) => {
        const done = pct >= st.next;
        const active = !done && (pct >= st.min || (idx === 0 && pct < st.min));
        const cls = done ? 'done' : active ? 'active' : 'wait';
        const statusTxt = done ? t('scan_st_done') : active ? t('scan_st_active') : t('scan_st_wait');
        return `
          <div class="scan-step-chip ${cls}">
            <span class="scan-step-dot" aria-hidden="true"></span>
            <span class="scan-step-name">${esc(st.label)}</span>
            <span class="scan-step-state">${esc(statusTxt)}</span>
          </div>`;
      }).join('');

      list.innerHTML = `
        <div class="scan-live-box">
          <div class="muted sm">${esc(state.scanMsg || t('scan_live_intro'))}</div>
          <div class="scan-steps-grid">${rows}</div>
        </div>`;
      return;
    }

    // 2. Post-scan: Show exact 6 scanned areas + actionable fixable findings
    const s = state.scan;
    const realPending = (s.findings || []).filter((f) => !f.applied && f.rec_id !== 'find_healthy');
    const fixablePending = realPending.filter((f) => f.action_type && f.action_type !== 'none');

    if (pill) {
      if (realPending.length > 0) {
        pill.textContent = t('scan_pill_fixes', { n: realPending.length });
        pill.className = 'badge-pill warn';
      } else {
        pill.textContent = t('scan_pill_clean');
        pill.className = 'badge-pill ok';
      }
    }
    if (reviewBtn) {
      reviewBtn.classList.toggle('hidden', fixablePending.length === 0);
    }

    const junkBytes = Number(s.total_junk_bytes || 0);
    const junkHot = junkBytes >= 150 * 1024 * 1024;
    const dlCnt = Number(s.downloads_recommended_count || s.large_downloads_count || 0);
    const suCnt = Number(s.startup_count || 0);
    const svcCnt = Number(s.running_services_count || 0);
    const defOn = s.defender_enabled !== false;
    const hasVillain = realPending.some((f) => String(f.rec_id || '').includes('villain'));
    const diskMetric = (state.metrics || []).find((m) => String(m.key || m.name || '').toLowerCase().includes('disk'));
    const diskSubVal = diskMetric ? (diskMetric.value || diskMetric.subtitle || t('scan_audit_clean')) : t('scan_audit_clean');
    const diskPct = diskMetric ? Math.round((Number(diskMetric.ratio) || 0) * 100) : 0;

    const auditTiles = [
      {
        title: t('scan_step_junk'),
        val: junkBytes > 0 ? (s.total_junk_human || formatBytes(junkBytes)) : t('scan_audit_clean'),
        tone: junkHot ? 'warn' : 'ok',
        nav: 'cleanup',
        sub: 'cookies',
      },
      {
        title: t('scan_step_dl'),
        val: dlCnt > 0 ? `${dlCnt} (${s.large_downloads_human || ''})` : t('scan_audit_clean'),
        tone: dlCnt > 0 ? 'warn' : 'ok',
        nav: 'cleanup',
        sub: 'downloads',
      },
      {
        title: t('scan_step_startup'),
        val: t('scan_audit_apps', { n: suCnt }),
        tone: suCnt >= 7 ? 'warn' : 'ok',
        nav: 'tools',
        sub: 'startup',
      },
      {
        title: t('scan_step_bg'),
        val: t('scan_audit_svcs', { n: svcCnt }),
        tone: hasVillain ? 'warn' : 'ok',
        nav: 'tools',
        sub: 'bloat',
      },
      {
        title: t('scan_step_dups'),
        val: diskSubVal,
        tone: diskPct >= 90 ? 'bad' : diskPct >= 80 ? 'warn' : 'ok',
        nav: 'cleanup',
        sub: 'storage',
      },
      {
        title: t('scan_step_security'),
        val: defOn ? t('scan_audit_def_on') : t('scan_audit_def_off'),
        tone: defOn ? 'ok' : 'bad',
        nav: 'tools',
        sub: 'integrity',
      },
    ];

    const findingNavTarget = (f) => {
      const id = String((f && f.rec_id) || '').toLowerCase();
      const act = String((f && f.action_type) || '').toLowerCase();
      const cat = String((f && f.category) || '').toLowerCase();
      if (id === 'find_junk') return { nav: 'cleanup', sub: 'cookies' };
      if (id === 'find_large_dl' || id === 'find_duplicates') return { nav: 'cleanup', sub: 'downloads' };
      if (id === 'find_disk_low' || id === 'find_disk_warn') return { nav: 'cleanup', sub: 'storage' };
      if (id === 'find_dev_disk_hogs') return { nav: 'cleanup', sub: 'devdisks' };
      if (id === 'find_startup' || id === 'villain_webview_cluster' || act === 'open_startup') return { nav: 'tools', sub: 'startup' };
      if (id === 'villain_trial_av' || id === 'villain_oem_bloat' || act === 'open_apps') return { nav: 'tools', sub: 'uninstaller' };
      if (id === 'villain_defender_off' || act === 'open_search_settings') return { nav: 'tools', sub: 'integrity' };
      if (id === 'find_ram_cap' || id === 'villain_os_eol' || id === 'find_uptime') return { nav: 'tools', sub: 'specs' };
      if (id === 'find_ram_high' || id.startsWith('villain_') || act === 'open_taskmgr') return { nav: 'tools', sub: 'bloat' };
      const catKey = String((f && f.category_key) || '').toLowerCase();
      if (id.includes('dns') || id.includes('net') || catKey === 'network' || cat.includes('ağ') || cat.includes('net')) return { nav: 'dns', sub: '' };
      if (catKey === 'startup') return { nav: 'tools', sub: 'startup' };
      if (catKey === 'storage') return { nav: 'cleanup', sub: 'storage' };
      if (catKey === 'security') return { nav: 'tools', sub: 'integrity' };
      if (id.includes('stutter') || id.includes('crash') || id.includes('error')) return { nav: 'tools', sub: 'stutter' };
      return { nav: 'tools', sub: 'bloat' };
    };

    const goToAppTarget = (nav, sub) => {
      if (nav === 'cleanup') {
        state.activeCleanTab = sub || 'cookies';
        navigateTo('cleanup');
      } else if (nav === 'dns') {
        navigateTo('dns');
      } else if (nav === 'tools') {
        navigateTo('tools', sub || 'uninstaller');
      }
    };

    const auditHtml = `
      <div class="scan-audit-grid">
        ${auditTiles.map((a) => `
          <button type="button" class="scan-audit-tile tone-${a.tone}" data-audit-nav="${a.nav}" data-audit-sub="${a.sub}">
            <span class="scan-audit-head">
              <span class="scan-audit-label">${esc(a.title)}</span>
              <i class="scan-audit-chev" data-ci="chevron-right" aria-hidden="true"></i>
            </span>
            <strong class="scan-audit-val">${esc(a.val)}</strong>
          </button>`).join('')}
      </div>`;

    let findingsHtml = '';
    if (!realPending.length) {
      findingsHtml = `<div class="empty-ok-state"><i data-ci="shield-check"></i><span>${esc(t('all_clear_msg'))}</span></div>`;
    } else {
      const goLbl = t('btn_go_section');
      findingsHtml = `
        <div class="scan-fixable-head">${esc(t('scan_fixable_heading', { n: realPending.length }))}</div>
        ${realPending.slice(0, 4).map((f) => {
          const impKey = String(f.impact_key || '').toLowerCase();
          const impLow = String(f.impact || '').toLowerCase();
          const tone = impKey === 'high' ? 'bad'
            : impKey === 'medium' ? 'warn'
            : impKey === 'good' ? 'ok'
            : (impKey === 'low' || impKey === 'info') ? 'blue'
            : (impLow.includes('high') || impLow.includes('yüksek')) ? 'bad'
            : (impLow.includes('med') || impLow.includes('orta')) ? 'warn'
            : 'blue';
          const canFix = f.action_type && f.action_type !== 'none';
          const target = findingNavTarget(f);
          return `
            <div class="finding-row">
              <div class="row-main">
                <div class="row-title">
                  <span>${esc(f.title)}</span>
                  <span class="badge-pill ${tone}">${esc(f.impact)}</span>
                </div>
                <div class="row-sub">${esc(f.description)}</div>
              </div>
              <div class="row-actions">
                ${canFix ? `<button type="button" class="btn-secondary sm" data-inspect-finding="${esc(f.rec_id)}">${esc(t('btn_fix'))}</button>` : ''}
                <button type="button" class="icon-btn sm finding-go-btn" data-finding-nav="${target.nav}" data-finding-sub="${target.sub}" title="${esc(goLbl)}" aria-label="${esc(goLbl)}"><i data-ci="arrow-right"></i></button>
              </div>
            </div>`;
        }).join('')}
        ${realPending.length > 4 ? `<div style="display:flex;justify-content:flex-end;"><button type="button" class="btn-ghost sm" data-findings-more="1">+${realPending.length - 4} — ${esc(t('btn_review_all'))}</button></div>` : ''}`;
    }

    list.innerHTML = `${auditHtml}${findingsHtml}`;
    hydrateIcons(list);

    list.querySelectorAll('[data-findings-more]').forEach((btn) => {
      btn.addEventListener('click', () => openFixPlanModal());
    });

    list.querySelectorAll('[data-audit-nav]').forEach((btn) => {
      btn.addEventListener('click', () => goToAppTarget(btn.dataset.auditNav, btn.dataset.auditSub));
    });
    list.querySelectorAll('[data-inspect-finding]').forEach((btn) => {
      btn.addEventListener('click', () => openFixPlanModal([btn.dataset.inspectFinding]));
    });
    list.querySelectorAll('[data-finding-nav]').forEach((btn) => {
      btn.addEventListener('click', () => goToAppTarget(btn.dataset.findingNav, btn.dataset.findingSub));
    });
  }

  function renderHome() {
    renderMetrics();
    renderModes();
    renderFindings();
  }

  // ==================== PERFORMANCE MODE OPT-IN CONFIRMATION MODAL ====================
  async function openModeConfirmModal(capsuleId) {
    const dlg = $('dryRunModal');
    if (!dlg) return;
    state.pendingDryRunCapsuleId = capsuleId;
    $('dryRunTitle').textContent = t('dryrun_title');
    $('dryRunSub').textContent = t('dryrun_sub');
    $('dryRunMetaBar').textContent = t('loading');
    $('dryRunList').innerHTML = '';
    if ($('dryRunSelectBar')) $('dryRunSelectBar').classList.add('hidden');
    $('dryRunCountPill').textContent = '…';
    $('dryRunApplyBtn').disabled = true;
    showModalSafe(dlg);

    try {
      const res = await api('/api/capsule/preview', {
        method: 'POST',
        body: { capsule_id: capsuleId },
      });
      const pv = res.preview;
      if (!pv) throw new Error('No preview');
      const savedKeys = Array.isArray(res.saved_selected_keys) ? new Set(res.saved_selected_keys) : null;
      $('dryRunTitle').textContent = pv.capsule_title || t('dryrun_title');
      const baseMeta = pv.reversibility_summary || t('dryrun_meta_orig');
      $('dryRunMetaBar').textContent = savedKeys ? `${baseMeta} • ${t('dryrun_saved_note')}` : baseMeta;

      const items = pv.items || [];
      $('dryRunList').innerHTML = items.map((it) => {
        const isOptIn = !it.default_selected && !it.already_optimal;
        const alreadyActive = Boolean(it.already_optimal);
        // Keep already-applied items visibly CHECKED so the user clearly sees their remembered settings!
        const checked = alreadyActive
          ? true
          : (savedKeys ? savedKeys.has(it.key) : Boolean(it.default_selected));
        const disabled = alreadyActive;
        const badgeCls = alreadyActive ? 'ok' : isOptIn ? 'warn' : 'blue';
        const badgeTxt = alreadyActive
          ? t('dryrun_optimal_badge')
          : isOptIn
            ? t('dryrun_optin_badge')
            : t('dryrun_will_change');
        return `
          <label class="dryrun-row ${isOptIn ? 'is-optin' : ''}" style="cursor:${disabled ? 'default' : 'pointer'};">
            <input type="checkbox" class="std-check dryrun-item-chk" data-key="${esc(it.key)}" data-default="${it.default_selected ? '1' : '0'}" data-already="${alreadyActive ? '1' : '0'}" ${checked ? 'checked' : ''} ${disabled ? 'disabled' : ''}>
            <div class="row-main">
              <div class="row-title">
                <span>${esc(it.name)}</span>
                <span class="badge-pill ${badgeCls}">${esc(badgeTxt)}</span>
              </div>
              <div class="row-sub">${esc(it.current_value)} → <strong>${esc(it.target_value)}</strong></div>
              ${it.detail ? `<div class="muted sm">${esc(it.detail)}</div>` : ''}
              ${it.opt_in_warning ? `<div class="dryrun-warn-txt">${esc(it.opt_in_warning)}</div>` : ''}
            </div>
          </label>`;
      }).join('');

      const allChecks = Array.from(dlg.querySelectorAll('.dryrun-item-chk'));
      const selectable = Array.from(dlg.querySelectorAll('.dryrun-item-chk:not(:disabled)'));
      const selectBar = $('dryRunSelectBar');
      const masterChk = $('dryRunSelectAllChk');
      const safeBtn = $('dryRunSelectSafeBtn');
      const clearBtn = $('dryRunClearAllBtn');
      if (selectBar) selectBar.classList.toggle('hidden', selectable.length === 0);

      const updateCount = () => {
        const totalChecked = allChecks.filter((c) => c.checked).length;
        const actionableChecked = selectable.filter((c) => c.checked).length;
        $('dryRunCountPill').textContent = `${totalChecked} / ${items.length}`;
        $('dryRunApplyBtn').disabled = actionableChecked === 0;
        if (masterChk) {
          masterChk.checked = selectable.length > 0 && actionableChecked === selectable.length;
          masterChk.indeterminate = actionableChecked > 0 && actionableChecked < selectable.length;
        }
      };

      selectable.forEach((c) => c.addEventListener('change', updateCount));
      if (masterChk) {
        masterChk.onchange = () => {
          const next = masterChk.checked;
          selectable.forEach((c) => { c.checked = next; });
          updateCount();
        };
      }
      if (safeBtn) {
        safeBtn.onclick = () => {
          selectable.forEach((c) => { c.checked = c.dataset.default === '1'; });
          updateCount();
        };
      }
      if (clearBtn) {
        clearBtn.onclick = () => {
          selectable.forEach((c) => { c.checked = false; });
          updateCount();
        };
      }
      updateCount();
    } catch (_) {
      $('dryRunMetaBar').textContent = t('err_request');
    }
  }

  async function applyConfirmedMode() {
    const dlg = $('dryRunModal');
    const cid = state.pendingDryRunCapsuleId;
    if (!cid || !dlg) return;
    const selectedKeys = Array.from(dlg.querySelectorAll('.dryrun-item-chk:not(:disabled):checked')).map((c) => c.dataset.key);
    const rememberedKeys = Array.from(dlg.querySelectorAll('.dryrun-item-chk:checked')).map((c) => c.dataset.key);
    if (!selectedKeys.length) {
      toast(t('dryrun_none_selected'), 'warn');
      return;
    }
    const btn = $('dryRunApplyBtn');
    btn.disabled = true;
    try {
      const res = await api('/api/capsule/run', {
        method: 'POST',
        body: { capsule_id: cid, selected_keys: selectedKeys, remembered_keys: rememberedKeys },
      });
      dlg.close('applied');
      state.activeCapsuleId = res.active_capsule_id || cid;
      state.lastCapsuleSummary = res.summary || state.lastCapsuleSummary;
      if (state.capsulePrefs && typeof state.capsulePrefs === 'object') {
        state.capsulePrefs[cid] = rememberedKeys;
      }
      state.originalBaseline = res.original_baseline || state.originalBaseline;
      if (res.backups) state.backups = res.backups;
      if (res.ecoqos) state.ecoqos = res.ecoqos;
      renderHome();
      renderBackups();
      const deltaCard = $('capsuleDeltaCard');
      if (deltaCard) {
        const summary = res.summary || '';
        const ramTxt = res.delta && res.delta.ram_delta_text ? ` • ${res.delta.ram_delta_text}` : '';
        state.lastCapsuleSummary = `${summary}${ramTxt}`;
        deltaCard.innerHTML = `
          <span><strong>${esc(summary)}</strong>${esc(ramTxt)}</span>
          <button type="button" class="btn-outline-warn sm" id="deltaRestoreOrigBtn">${esc(t('btn_restore_original'))}</button>`;
        deltaCard.classList.remove('hidden');
        const rb = $('deltaRestoreOrigBtn');
        if (rb) rb.addEventListener('click', restoreOriginalBaseline);
      }
      toast(res.summary || t('btn_apply'), res.ok ? 'ok' : 'warn');
    } catch (_) {
      toast(t('err_request'), 'bad');
    } finally {
      btn.disabled = false;
    }
  }

  async function restoreOriginalBaseline() {
    try {
      const res = await api('/api/capsule/restore-original', { method: 'POST' });
      state.activeCapsuleId = res.active_capsule_id || '';
      state.lastCapsuleSummary = '';
      state.originalBaseline = res.original_baseline || null;
      if (res.backups) state.backups = res.backups;
      if (res.ecoqos) state.ecoqos = res.ecoqos;
      const deltaCard = $('capsuleDeltaCard');
      if (deltaCard) deltaCard.classList.add('hidden');
      renderHome();
      renderBackups();
      toast(res.message || t('restored_orig_ok'), res.ok ? 'ok' : 'warn');
      return Boolean(res.ok);
    } catch (_) {
      toast(t('err_request'), 'bad');
      return false;
    }
  }

  // ==================== REVIEW & FIX MODAL ====================
  async function openFixPlanModal(recIds = []) {
    const dlg = $('aiModal');
    if (!dlg) return;
    $('aiModalTitle').textContent = t('fix_modal_title');
    $('aiModalSub').textContent = '';
    $('aiModalScore').textContent = state.scan ? `${state.scan.health_score}/100` : '—';
    $('aiModalStream').innerHTML = `<div class="muted">${esc(t('loading'))}</div>`;
    $('aiModalRunBtn').classList.add('hidden');
    showModalSafe(dlg);

    try {
      const res = await api('/api/findings/plan', {
        method: 'POST',
        body: { rec_ids: recIds },
      });
      const plans = res.plans || [];
      state.pendingFixPlans = plans;
      if (!plans.length) {
        $('aiModalStream').innerHTML = `<div class="empty-ok-state"><i data-ci="shield-check"></i><span>${esc(t('all_clear_msg'))}</span></div>`;
        hydrateIcons($('aiModalStream'));
        return;
      }
      $('aiModalStream').innerHTML = plans.map((p) => {
        const steps = (p.steps || []).map((s) => `<li>${esc(s)}</li>`).join('');
        return `
          <div class="info-block">
            <div class="row-title">
              <span>${esc(p.finding_title)}</span>
              <span class="badge-pill blue">${esc(p.category)}</span>
            </div>
            <div class="row-sub"><strong>${esc(p.action_title)}</strong></div>
            ${steps ? `<ul class="clean-bullets">${steps}</ul>` : ''}
            ${p.safety_note ? `<div class="muted sm" style="margin-top:4px;">${esc(p.safety_note)}</div>` : ''}
          </div>`;
      }).join('');
      const runBtn = $('aiModalRunBtn');
      if (runBtn) {
        runBtn.textContent = t('btn_approve_fix');
        runBtn.disabled = false;
        runBtn.onclick = executePendingFixes;
        runBtn.classList.remove('hidden');
      }
    } catch (_) {
      $('aiModalStream').innerHTML = `<div class="muted">${esc(t('err_request'))}</div>`;
    }
  }

  async function executePendingFixes() {
    const btn = $('aiModalRunBtn');
    const plans = state.pendingFixPlans || [];
    if (!plans.length) return;
    btn.disabled = true;
    try {
      let lastMsg = '';
      for (const p of plans) {
        const res = await api('/api/findings/execute', {
          method: 'POST',
          body: { rec_id: p.rec_id },
        });
        if (res.scan) state.scan = res.scan;
        if (res.backups) state.backups = res.backups;
        if (res.message) lastMsg = res.message;
      }
      $('aiModal').close('applied');
      renderHome();
      renderBackups();
      toast(lastMsg || t('btn_approve_fix'), 'ok');
    } catch (_) {
      toast(t('err_request'), 'bad');
    } finally {
      btn.disabled = false;
    }
  }

  // ==================== SMART DNS & CONNECTION QUALITY ====================
  let dnsBenchRunning = false;
  async function runDnsBenchmark(silent = false) {
    if (dnsBenchRunning) return;
    dnsBenchRunning = true;
    const btn = $('dnsBenchBtn');
    if (btn) { btn.disabled = true; btn.classList.add('is-spinning'); }
    if ($('dnsBenchMetaPill')) $('dnsBenchMetaPill').textContent = t('dns_testing');
    try {
      state.dnsBench = await api('/api/dns/benchmark', { method: 'POST' });
      if (state.dnsBench.network) state.dnsStatus = Object.assign({}, state.dnsStatus, state.dnsBench.network);
      if ($('dnsBenchMetaPill')) $('dnsBenchMetaPill').textContent = t('dns_ready_pill');
      renderDnsView();
    } catch (_) {
      if (!silent) toast(t('err_request'), 'bad');
      if ($('dnsBenchMetaPill')) $('dnsBenchMetaPill').textContent = t('dns_ready_pill');
    } finally {
      dnsBenchRunning = false;
      if (btn) { btn.disabled = false; btn.classList.remove('is-spinning'); }
    }
  }

  async function applyDnsProvider(payload) {
    const res = await api('/api/dns/apply', { method: 'POST', body: payload });
    if (res.status) state.dnsStatus = res.status;
    if (res.backups) state.backups = res.backups;
    renderDnsView();
    renderBackups();
    toast(res.message || t('btn_apply'), res.ok ? 'ok' : 'warn');
  }

  function renderDnsLoadingState() {
    const statusGrid = $('dnsStatusGrid');
    if (statusGrid && !state.dnsStatus) {
      statusGrid.innerHTML = `
        <div class="dns-stat-tile">
          <div class="muted sm">${esc(t('dns_adapter'))}</div>
          <strong class="muted">${esc(t('loading'))}</strong>
        </div>
        <div class="dns-stat-tile">
          <div class="muted sm">${esc(t('dns_current'))}</div>
          <strong class="muted">...</strong>
        </div>
        <div class="dns-stat-tile">
          <div class="muted sm">${esc(t('dns_mode'))}</div>
          <strong class="muted">...</strong>
        </div>`;
    }
    const list = $('dnsProvidersList');
    if (list && !state.dnsStatus) {
      list.innerHTML = `
        <div class="dns-loading-box" role="status" aria-live="polite">
          <div class="dns-loading-head">
            <span class="dns-loading-spinner" aria-hidden="true"></span>
            <span>${esc(t('dns_loading_title'))}</span>
          </div>
          <div class="muted sm">${esc(t('dns_loading_sub'))}</div>
          <div class="scan-bar-track dns-loading-bar"><div class="scan-bar-fill"></div></div>
        </div>`;
    }
    const mGrid = $('netQualityMetricsGrid');
    if (mGrid && !state.dnsStatus && !state.netQuality) {
      mGrid.innerHTML = `<div class="muted sm" style="grid-column:1/-1;">${esc(t('loading'))}</div>`;
    }
    const pGrid = $('netLatencyParamsGrid');
    if (pGrid && !state.dnsStatus) {
      pGrid.innerHTML = `<div class="muted sm" style="grid-column:1/-1;">${esc(t('loading'))}</div>`;
    }
    if ($('dnsBenchMetaPill')) $('dnsBenchMetaPill').textContent = t('loading');
  }

  async function loadDnsStatus() {
    if (!state.dnsStatus) renderDnsLoadingState();
    try {
      state.dnsStatus = await api('/api/dns/status');
      renderDnsView();
      if (!state.dnsBench) {
        runDnsBenchmark(true);
      } else if ($('dnsBenchMetaPill')) {
        $('dnsBenchMetaPill').textContent = t('dns_ready_pill');
      }
    } catch (_) {
      if ($('dnsBenchMetaPill')) $('dnsBenchMetaPill').textContent = t('dns_ready_pill');
      const list = $('dnsProvidersList');
      if (list && !state.dnsStatus) {
        list.innerHTML = `<div class="empty-state">${esc(t('err_request'))}</div>`;
      }
      toast(t('err_request'), 'bad');
    }
  }

  function pingTone(ms) {
    const v = Number(ms);
    if (ms == null || !Number.isFinite(v)) return '';
    if (v < 40) return 'ok';
    if (v < 85) return 'warn';
    return 'bad';
  }
  function jitterTone(ms) {
    const v = Number(ms);
    if (ms == null || !Number.isFinite(v)) return '';
    if (v < 10) return 'ok';
    if (v <= 25) return 'warn';
    return 'bad';
  }
  function lossTone(pct) {
    const v = Number(pct);
    if (pct == null || !Number.isFinite(v)) return '';
    if (v <= 0) return 'ok';
    if (v <= 2) return 'warn';
    return 'bad';
  }
  function bufferbloatTone(bb) {
    if (!bb || !bb.ok || !bb.grade_letter) return '';
    const g = String(bb.grade_letter).trim().toUpperCase();
    if (g.startsWith('A')) return 'ok';
    if (g.startsWith('B') || g.startsWith('C')) return 'warn';
    return 'bad';
  }
  function toneBtnClass(tone) {
    if (tone === 'bad') return 'btn-tonal-danger';
    if (tone === 'warn') return 'btn-tonal-warn';
    return 'btn-tonal';
  }
  function toneGlyph(tone) {
    if (tone === 'ok') return '✓';
    if (tone === 'warn') return '!';
    if (tone === 'bad') return '✕';
    return '';
  }

  function renderDnsView() {
    const st = state.dnsStatus;
    if (!st) return;

    const statusGrid = $('dnsStatusGrid');
    if (statusGrid) {
      const curDns = (st.servers || []).length ? st.servers.join(', ') : t('dns_dhcp');
      statusGrid.innerHTML = `
        <div class="dns-stat-tile">
          <div class="muted sm">${esc(t('dns_adapter'))}</div>
          <strong>${esc(st.adapter_name || '—')}</strong>
        </div>
        <div class="dns-stat-tile">
          <div class="muted sm">${esc(t('dns_current'))}</div>
          <strong>${esc(curDns)}</strong>
        </div>
        <div class="dns-stat-tile">
          <div class="muted sm">${esc(t('dns_mode'))}</div>
          <strong>${esc(st.is_dhcp ? t('dns_dhcp') : (st.provider_name || t('dns_static')))}</strong>
        </div>`;
    }

    const snapBtn = $('dnsRevertSnapBtn');
    if (snapBtn) snapBtn.classList.toggle('hidden', !st.active_snapshot);

    const activeIps = new Set(st.servers || []);
    const bench = state.dnsBench;
    const hasBench = Boolean(bench && Array.isArray(bench.results) && bench.results.length);
    const rawRows = hasBench ? bench.results.slice() : (st.providers || []).slice();
    if (hasBench) {
      rawRows.sort((a, b) => {
        const ra = a.reachable && a.avg_ms != null ? 0 : 1;
        const rb = b.reachable && b.avg_ms != null ? 0 : 1;
        if (ra !== rb) return ra - rb;
        return (Number(a.avg_ms) || 9999) - (Number(b.avg_ms) || 9999);
      });
    }

    const best = hasBench ? rawRows.find((r) => r.reachable && r.avg_ms != null) : null;
    const picksBanner = $('dnsTopPicksBanner');
    if (picksBanner) {
      if (best) {
        const bestIsActive = activeIps.has(best.primary);
        const bestTone = pingTone(best.avg_ms) || 'ok';
        picksBanner.className = `surface-card dns-top-picks tone-${bestTone}`;
        picksBanner.innerHTML = `
          <span>${esc(t('dns_fastest_pick', { name: best.name, ms: Number(best.avg_ms).toFixed(1) }))}</span>
          ${bestIsActive
            ? `<span class="badge-pill ok">${esc(t('dns_btn_active'))}</span>`
            : `<button type="button" class="${toneBtnClass(bestTone)} sm" id="dnsApplyFastestBtn">${esc(t('dns_apply_fastest'))}</button>`}`;
        const fb = $('dnsApplyFastestBtn');
        if (fb) {
          fb.addEventListener('click', async () => {
            fb.disabled = true;
            try {
              await applyDnsProvider({
                provider_id: best.id || '',
                primary: best.primary || '',
                secondary: best.secondary || '',
                label: best.name || '',
              });
            } catch (_) { toast(t('err_request'), 'bad'); }
            finally { fb.disabled = false; }
          });
        }
      } else {
        picksBanner.classList.add('hidden');
      }
    }

    const maxMs = Math.max(
      ...rawRows.map((r) => (r.reachable && r.avg_ms != null ? Number(r.avg_ms) : 0)),
      60
    );

    const list = $('dnsProvidersList');
    if (list) {
      list.innerHTML = rawRows.map((p, idx) => {
        const isActive = activeIps.has(p.primary);
        const reachable = p.avg_ms != null && (p.reachable !== false);
        const msNum = reachable ? Number(p.avg_ms) : null;
        const isBest = Boolean(best && best.primary === p.primary);
        let qualTxt = t('dns_qual_measuring');
        let tone = '';
        let barPct = 0;
        if (hasBench) {
          if (!reachable) {
            qualTxt = t('dns_qual_unreach');
            tone = 'bad';
            barPct = 100;
          } else {
            tone = pingTone(msNum);
            if (msNum < 20) {
              qualTxt = t('dns_qual_excellent');
              barPct = Math.max(12, Math.round((msNum / maxMs) * 100));
            } else if (msNum < 40) {
              qualTxt = t('dns_qual_good');
              barPct = Math.max(20, Math.round((msNum / maxMs) * 100));
            } else if (msNum < 85) {
              qualTxt = t('dns_qual_moderate');
              barPct = Math.max(32, Math.round((msNum / maxMs) * 100));
            } else {
              qualTxt = t('dns_qual_slow');
              barPct = Math.max(45, Math.round((msNum / maxMs) * 100));
            }
          }
        }
        const rowCls = [
          isActive ? 'is-active' : '',
          isBest ? 'is-best' : '',
          tone ? `tone-${tone}` : '',
        ].filter(Boolean).join(' ');
        const applyCls = (isBest && tone) ? toneBtnClass(tone) : 'btn-secondary';
        return `
          <div class="dns-rank-row ${rowCls}">
            <div class="dns-rank-num">#${idx + 1}</div>
            <div class="row-main">
              <div class="row-title">
                <strong>${esc(p.name)}</strong>
                ${isBest ? `<span class="badge-pill ${tone || 'ok'}">${esc(t('dns_rank_best'))}</span>` : ''}
              </div>
              <div class="row-sub">${esc(p.primary)}${p.secondary ? ` / ${esc(p.secondary)}` : ''}${p.tagline ? ` — ${esc(p.tagline)}` : ''}</div>
            </div>
            <div class="dns-ping-col">
              <div class="dns-ping-top">
                <span class="badge-pill ${tone}">${msNum != null ? `${msNum.toFixed(1)} ms` : '—'}</span>
                <span class="muted sm">${esc(qualTxt)}</span>
              </div>
              <div class="dns-ping-bar"><div class="dns-ping-fill ${tone}" style="width:${barPct}%"></div></div>
            </div>
            <div class="row-actions" style="justify-content:flex-end;">
              ${isActive
                ? `<button type="button" class="btn-active-state" disabled>${esc(t('dns_btn_active'))}</button>`
                : `<button type="button" class="${applyCls} sm" style="width:100%;"
                    data-dns-apply="${esc(p.id || '')}"
                    data-dns-primary="${esc(p.primary || '')}"
                    data-dns-secondary="${esc(p.secondary || '')}"
                    data-dns-label="${esc(p.name || '')}">
                    ${esc(t('btn_apply'))}
                  </button>`}
            </div>
          </div>`;
      }).join('');
      list.querySelectorAll('[data-dns-apply]').forEach((btn) => {
        btn.addEventListener('click', async () => {
          btn.disabled = true;
          try {
            await applyDnsProvider({
              provider_id: btn.dataset.dnsApply,
              primary: btn.dataset.dnsPrimary,
              secondary: btn.dataset.dnsSecondary,
              label: btn.dataset.dnsLabel,
            });
          } catch (_) {
            toast(t('err_request'), 'bad');
            btn.disabled = false;
          }
        });
      });
    }

    renderNetworkQuality(st.network_latency);
  }

  function renderNetworkQuality(latStatus) {
    const q = state.netQuality;
    const lat = (q && q.network_latency) || latStatus || (state.dnsStatus && state.dnsStatus.network_latency);

    const mGrid = $('netQualityMetricsGrid');
    if (mGrid) {
      if (q && q.ping) {
        const p = q.ping;
        const bb = q.bufferbloat;
        const lossVal = p.packet_loss_pct ?? p.loss_pct ?? 0;
        const bbLabel = bb && bb.ok
          ? `${bb.grade_letter || 'A'} (+${bb.delta_ms ?? 0} ms)`
          : (bb && bb.classification ? bb.classification : '—');
        const pTone = pingTone(p.avg_ms);
        const jTone = jitterTone(p.jitter_ms);
        const lTone = lossTone(lossVal);
        const bTone = bufferbloatTone(bb);
        const tile = (label, val, tone) => `
          <div class="netq-metric-tile ${tone ? `tone-${tone}` : ''}">
            <div class="netq-metric-head">
              <span class="muted sm">${esc(label)}</span>
              ${tone ? `<span class="netq-metric-mark" aria-hidden="true">${toneGlyph(tone)}</span>` : ''}
            </div>
            <strong>${esc(val)}</strong>
          </div>`;
        mGrid.innerHTML = [
          tile(t('netq_ping'), p.avg_ms != null ? `${p.avg_ms} ms` : '—', pTone),
          tile(t('netq_jitter'), p.jitter_ms != null ? `${p.jitter_ms} ms` : '—', jTone),
          tile(t('netq_loss'), `${lossVal}%`, lTone),
          tile(t('netq_bloat'), bbLabel, bTone),
        ].join('');
        const stPill = $('netQualityStatusPill');
        if (stPill) {
          const rank = { bad: 3, warn: 2, ok: 1 };
          const worst = [pTone, jTone, lTone, bTone].reduce((acc, cur) => ((rank[cur] || 0) > (rank[acc] || 0) ? cur : acc), '');
          stPill.className = `badge-pill ${worst}`.trim();
        }
      } else {
        mGrid.innerHTML = `<div class="muted sm" style="grid-column:1/-1;">${esc(t('netq_no_test'))}</div>`;
      }
    }

    const targetsSec = $('netQualityTargetsSection');
    const targetsList = $('netQualityTargetsList');
    if (targetsSec && targetsList && q && Array.isArray(q.targets_ranked) && q.targets_ranked.length) {
      targetsSec.classList.remove('hidden');
      const curServers = new Set(((state.dnsStatus && state.dnsStatus.servers) || []).map((s) => String(s).trim()));
      const DNS_IP_MAP = {
        '1.1.1.1': { id: 'cloudflare', secondary: '1.0.0.1' },
        '8.8.8.8': { id: 'google', secondary: '8.8.4.4' },
        '9.9.9.9': { id: 'quad9', secondary: '149.112.112.112' },
        '94.140.14.14': { id: 'adguard', secondary: '94.140.15.15' },
        '208.67.222.222': { id: 'opendns', secondary: '208.67.220.220' },
        '4.2.2.1': { id: '', secondary: '4.2.2.2' },
      };
      targetsList.innerHTML = q.targets_ranked.slice(0, 6).map((r, idx) => {
        const name = r.target_name || r.name || 'DNS';
        const ip = String(r.target_ip || r.ip || '').trim();
        const meta = DNS_IP_MAP[ip] || { id: '', secondary: '' };
        const isActive = Boolean(ip && curServers.has(ip));
        const isBest = idx === 0 && r.avg_ms != null;
        const tone = pingTone(r.avg_ms);
        const cardCls = [
          isActive ? 'is-active' : '',
          isBest ? 'is-best' : '',
          tone ? `tone-${tone}` : '',
        ].filter(Boolean).join(' ');
        const btnCls = (isBest && tone) ? toneBtnClass(tone) : 'btn-secondary';
        return `
        <div class="netq-target-card ${cardCls}">
          <div class="row-main">
            <div class="row-title"><span>${esc(name)}</span><span class="muted sm">${esc(ip)}</span></div>
            <div class="row-sub">${esc(r.region || '')}</div>
          </div>
          <div class="netq-target-right">
            <span class="badge-pill ${tone}">${r.avg_ms != null ? `${r.avg_ms} ms` : '—'}</span>
            ${isActive
              ? `<button type="button" class="btn-active-state xs" disabled>${esc(t('dns_btn_active'))}</button>`
              : `<button type="button" class="${btnCls} xs"
                  data-netq-dns-id="${esc(meta.id)}"
                  data-netq-dns-primary="${esc(ip)}"
                  data-netq-dns-secondary="${esc(meta.secondary)}"
                  data-netq-dns-label="${esc(name)}">${esc(t('btn_apply'))}</button>`}
          </div>
        </div>`;
      }).join('');

      targetsList.querySelectorAll('[data-netq-dns-primary]').forEach((btn) => {
        btn.addEventListener('click', async () => {
          btn.disabled = true;
          try {
            await applyDnsProvider({
              provider_id: btn.dataset.netqDnsId || '',
              primary: btn.dataset.netqDnsPrimary || '',
              secondary: btn.dataset.netqDnsSecondary || '',
              label: btn.dataset.netqDnsLabel || '',
            });
          } catch (_) {
            toast(t('err_request'), 'bad');
            btn.disabled = false;
          }
        });
      });
    } else if (targetsSec) {
      targetsSec.classList.add('hidden');
    }

    if (lat) {
      const badge = $('netLatencyModeBadge');
      if (badge) {
        badge.textContent = lat.is_optimized ? t('netq_optimized') : t('netq_standard');
        badge.className = `badge-pill ${lat.is_optimized ? 'ok' : ''}`;
      }
      const pGrid = $('netLatencyParamsGrid');
      if (pGrid) {
        pGrid.innerHTML = (lat.params || []).map((pr) => `
          <div class="netq-param-tile">
            <div class="row-title"><span>${esc(pr.label)}</span></div>
            <div class="muted sm">${esc(pr.current_display)} → <strong>${esc(pr.target_display)}</strong></div>
          </div>`).join('');
      }
      const fSum = $('netLatencyFooterSummary');
      if (fSum) fSum.textContent = lat.adapter_name || '';
    }
  }

  // ==================== STORAGE & CLEANUP ====================
  function syncDefaultCleanupSelection() {
    state.selectedCleanupIds = new Set(
      (state.cleanupItems || [])
        .filter((it) => it.default_selected && Number(it.total_bytes) > 0)
        .map((it) => it.item_id)
    );
  }

  function renderCleanupList() {
    const list = $('cleanupItemsList');
    if (!list) return;
    const items = state.cleanupItems || [];
    if (!items.length) {
      list.innerHTML = `<div class="muted sm">${esc(t('empty_cleanup'))}</div>`;
    } else {
      list.innerHTML = items.map((it) => {
        const checked = state.selectedCleanupIds.has(it.item_id);
        return `
          <label class="list-row" style="cursor:pointer;">
            <input type="checkbox" class="std-check cleanup-chk" data-id="${esc(it.item_id)}" ${checked ? 'checked' : ''}>
            <div class="row-main">
              <div class="row-title">
                <span>${esc(it.name)}</span>
                <span class="badge-pill">${esc(it.size_human)}</span>
                ${it.is_cookie ? `<span class="badge-pill warn">${esc(t('cookie_warn_tag'))}</span>` : ''}
              </div>
              <div class="row-sub">${esc(it.description)}</div>
            </div>
          </label>`;
      }).join('');
      list.querySelectorAll('.cleanup-chk').forEach((chk) => {
        chk.addEventListener('change', () => {
          if (chk.checked) state.selectedCleanupIds.add(chk.dataset.id);
          else state.selectedCleanupIds.delete(chk.dataset.id);
          updateCleanupSummary();
        });
      });
    }
    updateCleanupSummary();
  }

  function updateCleanupSummary() {
    const items = state.cleanupItems || [];
    let cnt = 0;
    let bytes = 0;
    for (const it of items) {
      if (state.selectedCleanupIds.has(it.item_id)) {
        cnt += 1;
        bytes += Number(it.total_bytes) || 0;
      }
    }
    const sum = $('cleanupSelSummary');
    if (sum) sum.textContent = cnt ? t('selected_summary', { n: cnt, size: formatBytes(bytes) }) : t('nothing_selected');
    const runBtn = $('cleanupRunBtn');
    if (runBtn) runBtn.disabled = cnt === 0;

    const hasUndo = (state.backups.cleanup_backups || []).some((b) => !b.reverted && !b.purged);
    if ($('cleanupUndoTopBtn')) $('cleanupUndoTopBtn').disabled = !hasUndo;
    if ($('cleanupUndoFooterBtn')) $('cleanupUndoFooterBtn').disabled = !hasUndo;
  }

  async function renderCleanupTab(tab, force = false) {
    state.activeCleanTab = tab;
    const panels = {
      cookies: 'cleanupCookiesPanel',
      storage: 'cleanupStoragePanel',
      downloads: 'cleanupDownloadsPanel',
      devdisks: 'cleanupDevDisksPanel',
    };
    document.querySelectorAll('[data-clean-tab]').forEach((b) => {
      const active = b.dataset.cleanTab === tab;
      b.classList.toggle('active', active);
      b.setAttribute('aria-selected', active ? 'true' : 'false');
    });
    for (const [k, pid] of Object.entries(panels)) {
      const p = $(pid);
      if (p) p.hidden = k !== tab;
    }

    if (tab === 'cookies') {
      renderCleanupList();
    } else if (tab === 'storage') {
      await loadStorageRadar(force);
    } else if (tab === 'downloads') {
      await loadDownloadsLifecycle(force);
    } else if (tab === 'devdisks') {
      await loadDevDisks(force);
    }
  }

  async function loadStorageRadar(force = false, path = 'C:\\') {
    const stage = $('cleanupStorageStage');
    if (!stage) return;
    if (!force && state.storageRadar && path === 'C:\\') {
      renderStorageRadar(state.storageRadar);
      return;
    }
    stage.innerHTML = `<div class="muted">${esc(t('loading'))}</div>`;
    try {
      const rep = await api(`/api/tools/storage-radar?path=${encodeURIComponent(path)}`);
      state.storageRadar = rep;
      renderStorageRadar(rep);
    } catch (_) {
      stage.innerHTML = `<div class="muted">${esc(t('err_request'))}</div>`;
    }
  }

  function renderStorageRadar(rep) {
    const stage = $('cleanupStorageStage');
    if (!stage || !rep) return;

    const drivesHtml = (rep.drives || []).map((d) => {
      const pct = Math.min(100, Math.max(0, Math.round(d.used_pct || 0)));
      const cls = pct >= 90 ? 'bad' : pct >= 75 ? 'warn' : 'good';
      return `
        <div class="metric-box">
          <div class="row-title"><span>${esc(d.letter)}</span><span class="badge-pill">${esc(t('free_gb_unit', { free: d.free_gb.toFixed(1), total: d.total_gb.toFixed(0) }))}</span></div>
          <div class="progress-track"><div class="progress-fill ${cls}" style="width:${pct}%"></div></div>
        </div>`;
    }).join('');

    const smartHtml = (rep.physical_disks || []).map((d) => {
      const cls = d.severity === 'critical' ? 'bad' : d.severity === 'warn' ? 'warn' : 'ok';
      const meta = [d.media_type, d.bus_type, d.size_human, d.temperature_c != null ? `${d.temperature_c}°C` : ''].filter(Boolean).join(' — ');
      return `
        <div class="list-row">
          <div class="row-main">
            <div class="row-title"><span>${esc(d.name)}</span><span class="badge-pill ${cls}">${esc(d.health_status)}</span></div>
            <div class="row-sub">${esc(meta)}${d.smart_note ? ` — ${esc(d.smart_note)}` : ''}</div>
          </div>
        </div>`;
    }).join('');

    const heavyHtml = (rep.heavy_items || []).map((h) => `
      <div class="list-row">
        <div class="row-main">
          <div class="row-title"><span>${esc(h.name)}</span><span class="badge-pill">${esc(h.size_human)}</span></div>
          <div class="row-sub">${esc(h.undo_note || h.path)}</div>
        </div>
        <div class="row-actions">
          ${h.reclaimable && h.action_kind ? `<button type="button" class="btn-secondary sm" data-storage-act="${esc(h.item_id)}">${esc(h.action_label || t('btn_apply'))}</button>` : ''}
          ${h.path ? `<button type="button" class="btn-ghost sm" data-open-path="${esc(h.path)}">${esc(t('btn_open_folder'))}</button>` : ''}
        </div>
      </div>`).join('');

    stage.innerHTML = `
      <div class="stack-md">
        <div><h3>${esc(t('disk_drives'))}</h3><div class="dns-status-grid" style="margin-top:8px;">${drivesHtml}</div></div>
        ${smartHtml ? `<div><h3>${esc(t('disk_smart'))}</h3><div class="clean-list" style="margin-top:8px;">${smartHtml}</div></div>` : ''}
        ${heavyHtml ? `<div><h3>${esc(t('disk_heavy'))}</h3><div class="clean-list" style="margin-top:8px;">${heavyHtml}</div></div>` : ''}
      </div>`;

    stage.querySelectorAll('[data-open-path]').forEach((b) => {
      b.addEventListener('click', () => openPathInExplorer(b.dataset.openPath));
    });
    stage.querySelectorAll('[data-storage-act]').forEach((b) => {
      b.addEventListener('click', async () => {
        b.disabled = true;
        try {
          const res = await api('/api/tools/storage-action', { method: 'POST', body: { item_id: b.dataset.storageAct } });
          if (res.backups) state.backups = res.backups;
          toast(res.message || t('btn_apply'), res.ok ? 'ok' : 'warn');
          await loadStorageRadar(true);
        } catch (_) { toast(t('err_request'), 'bad'); }
        finally { b.disabled = false; }
      });
    });
  }

  async function openPathInExplorer(path) {
    try {
      const res = await api('/api/tools/open-path', { method: 'POST', body: { path } });
      if (!res.ok) toast(res.message || t('err_request'), 'warn');
    } catch (_) { toast(t('err_request'), 'bad'); }
  }

  async function loadDownloadsLifecycle(force = false) {
    const list = $('downloadsLifecycleList');
    if (!list) return;
    if (!force && state.downloads) { renderDownloadsList(); return; }
    list.innerHTML = `<div class="muted">${esc(t('loading'))}</div>`;
    try {
      const res = await api(`/api/downloads/lifecycle?days=${state.dlMinDays}`);
      state.downloads = res.items || [];
      state.selectedDownloadIds = new Set(state.downloads.filter((d) => d.default_selected && !d.protected).map((d) => d.item_id));
      renderDownloadsList();
    } catch (_) {
      list.innerHTML = `<div class="muted">${esc(t('err_request'))}</div>`;
    }
  }

  function renderDownloadsList() {
    const list = $('downloadsLifecycleList');
    const statsEl = $('dlLifecycleStats');
    const items = state.downloads || [];
    if (!list) return;

    if (statsEl) {
      const totalB = items.reduce((acc, d) => acc + (Number(d.size_bytes) || 0), 0);
      const opts = [
        [30, t('dl_filter_30')],
        [60, t('dl_filter_60')],
        [14, t('dl_filter_14')],
        [0, t('dl_filter_all')],
      ];
      statsEl.innerHTML = `
        <div class="row-inline">
          <div class="seg-group" role="group">
            ${opts.map(([dVal, lbl]) => `<button type="button" class="seg-btn ${state.dlMinDays === dVal ? 'active' : ''}" data-dl-days="${dVal}">${esc(lbl)}</button>`).join('')}
          </div>
          <span class="badge-pill blue">${esc(t('dl_stats_summary', { n: items.length, size: formatBytes(totalB) }))}</span>
        </div>`;
      statsEl.querySelectorAll('[data-dl-days]').forEach((b) => {
        b.addEventListener('click', () => {
          const next = Number(b.dataset.dlDays);
          if (next !== state.dlMinDays) {
            state.dlMinDays = next;
            state.downloads = null;
            loadDownloadsLifecycle(true);
          }
        });
      });
    }

    if (!items.length) {
      list.innerHTML = `<div class="muted sm">${esc(t('empty_downloads'))}</div>`;
      $('dlSelSummary').textContent = t('nothing_selected');
      $('recycleDownloadsBtn').disabled = true;
      if ($('dlCleanTopBtn')) {
        $('dlCleanTopBtn').disabled = true;
        $('dlCleanTopBtn').textContent = t('btn_clean_now');
      }
      return;
    }
    list.innerHTML = items.map((d) => {
      const checked = !d.protected && state.selectedDownloadIds.has(d.item_id);
      const extPill = d.extension ? `<span class="badge-pill">${esc(d.extension.toUpperCase())}</span>` : '';
      return `
        <label class="list-row dl-file-row" data-dl-id="${esc(d.item_id)}" data-dl-path="${esc(d.path)}" data-dl-prot="${d.protected ? '1' : '0'}" style="cursor:${d.protected ? 'default' : 'pointer'};">
          <input type="checkbox" class="std-check dl-chk" data-id="${esc(d.item_id)}" data-path="${esc(d.path)}" data-bytes="${Number(d.size_bytes) || 0}" ${checked ? 'checked' : ''} ${d.protected ? 'disabled' : ''}>
          <div class="row-main">
            <div class="row-title">
              <span>${esc(d.name)}</span>
              ${extPill}
              <span class="badge-pill">${esc(d.size_human)}</span>
              <span class="badge-pill ${d.protected ? 'ok' : 'warn'}">${esc(d.protected ? t('protected_tag') : d.status_label)}</span>
            </div>
            <div class="row-sub">${esc(d.recommendation)}</div>
          </div>
        </label>`;
    }).join('');

    list.querySelectorAll('.dl-file-row').forEach((row) => {
      row.addEventListener('contextmenu', (ev) => {
        ev.preventDefault();
        const filePath = row.dataset.dlPath || '';
        const fileId = row.dataset.dlId || '';
        const isProt = row.dataset.dlProt === '1';
        showFileContextMenu(ev.clientX, ev.clientY, {
          path: filePath,
          canRecycle: !isProt && Boolean(fileId),
          onRecycle: async () => {
            try {
              const res = await api('/api/downloads/recycle', {
                method: 'POST',
                body: { item_ids: [fileId], paths: [filePath], min_days: state.dlMinDays },
              });
              state.downloads = res.items || [];
              state.selectedDownloadIds.delete(fileId);
              if (res.backups) state.backups = res.backups;
              renderDownloadsList();
              renderBackups();
              const msg = res.ok
                ? t('recycled_summary', { n: res.moved || 0, size: res.freed_human || '0 B' })
                : t('recycled_none');
              if ($('dlFeedback')) $('dlFeedback').textContent = msg;
              toast(msg, res.ok ? 'ok' : 'warn');
            } catch (_) { toast(t('err_request'), 'bad'); }
          },
        });
      });
    });

    const updateDlSum = () => {
      let n = 0; let bytes = 0;
      list.querySelectorAll('.dl-chk').forEach((c) => {
        if (c.checked) { n += 1; bytes += Number(c.dataset.bytes) || 0; state.selectedDownloadIds.add(c.dataset.id); }
        else state.selectedDownloadIds.delete(c.dataset.id);
      });
      $('dlSelSummary').textContent = n ? t('selected_summary', { n, size: formatBytes(bytes) }) : t('nothing_selected');
      const lbl = n ? `${t('btn_clean_now')} (${n})` : t('btn_clean_now');
      $('recycleDownloadsBtn').disabled = n === 0;
      $('recycleDownloadsBtn').textContent = lbl;
      if ($('dlCleanTopBtn')) {
        $('dlCleanTopBtn').disabled = n === 0;
        $('dlCleanTopBtn').textContent = lbl;
      }
    };
    list.querySelectorAll('.dl-chk').forEach((c) => c.addEventListener('change', updateDlSum));
    updateDlSum();
  }

  async function loadDevDisks(force = false) {
    const list = $('cleanupDevDisksList');
    if (!list) return;
    if (!force && state.devDisks) { renderDevDisks(); return; }
    list.innerHTML = `<div class="muted">${esc(t('loading'))}</div>`;
    try {
      const res = await api('/api/tools/bloatware');
      state.devDisks = res.dev_disks || [];
      renderDevDisks();
    } catch (_) {
      list.innerHTML = `<div class="muted">${esc(t('err_request'))}</div>`;
    }
  }

  function renderDevDisks() {
    const list = $('cleanupDevDisksList');
    if (!list) return;
    const items = (state.devDisks || []).filter((d) => d.exists && Number(d.total_bytes) > 0);
    if (!items.length) {
      list.innerHTML = `<div class="muted sm">${esc(t('empty_devdisks'))}</div>`;
      return;
    }
    list.innerHTML = items.map((d) => `
      <div class="list-row">
        <div class="row-main">
          <div class="row-title"><span>${esc(d.name)}</span><span class="badge-pill">${esc(d.size_human)}</span></div>
          <div class="row-sub">${esc(d.hint)}</div>
          <div class="code-preview">${esc(d.path)}</div>
        </div>
        <div class="row-actions">
          <button type="button" class="btn-secondary sm" data-open-path="${esc(d.path)}">${esc(t('btn_open_folder'))}</button>
        </div>
      </div>`).join('');
    list.querySelectorAll('[data-open-path]').forEach((b) => b.addEventListener('click', () => openPathInExplorer(b.dataset.openPath)));
  }

  // ==================== BACKUPS & RESTORE ====================
  function renderBackups() {
    const bk = state.backups || {};
    const vs = bk.value_summary || {};
    const grid = $('valueLedgerGrid');
    if (grid) {
      grid.innerHTML = `
        <div class="stat-card"><div class="stat-label">${esc(t('val_freed'))}</div><div class="stat-value">${esc(vs.total_freed_human || '0 B')}</div></div>
        <div class="stat-card"><div class="stat-label">${esc(t('val_modes'))}</div><div class="stat-value">${vs.capsules_run_count ?? 0}</div></div>
        <div class="stat-card"><div class="stat-label">${esc(t('val_startup'))}</div><div class="stat-value">${vs.startup_optimized_count ?? 0}</div></div>
        <div class="stat-card"><div class="stat-label">${esc(t('val_snaps'))}</div><div class="stat-value">${vs.total_snapshots_count ?? 0}</div></div>`;
    }

    const snaps = bk.snapshots || [];
    if ($('snapCountBadge')) $('snapCountBadge').textContent = String(snaps.length);
    const snapList = $('snapshotsList');
    if (snapList) {
      if (!snaps.length) {
        snapList.innerHTML = `<div class="muted sm">${esc(t('empty_snaps'))}</div>`;
      } else {
        snapList.innerHTML = snaps.map((s) => {
          const ch = (s.changes_summary || []).slice(0, 3).map((c) => `<li>${esc(c)}</li>`).join('');
          return `
            <div class="list-row">
              <div class="row-main">
                <div class="row-title">
                  <span>${esc(s.label)}</span>
                  ${s.reverted ? `<span class="badge-pill ok">${esc(t('reverted_tag'))}</span>` : ''}
                </div>
                <div class="muted sm">${esc(s.created_at)}</div>
                ${ch ? `<ul class="clean-bullets">${ch}</ul>` : ''}
              </div>
              <div class="row-actions">
                <button type="button" class="btn-secondary sm" data-snap-restore="${esc(s.snapshot_id)}">${esc(t('btn_restore'))}</button>
                <button type="button" class="btn-ghost sm" data-snap-del="${esc(s.snapshot_id)}">${esc(t('btn_delete'))}</button>
              </div>
            </div>`;
        }).join('');
        snapList.querySelectorAll('[data-snap-restore]').forEach((b) => {
          b.addEventListener('click', async () => {
            b.disabled = true;
            try {
              const res = await api('/api/backups/restore', { method: 'POST', body: { snapshot_id: b.dataset.snapRestore } });
              if (res.backups) state.backups = res.backups;
              state.activeCapsuleId = res.active_capsule_id || '';
              if (res.scan) state.scan = res.scan;
              renderHome();
              renderBackups();
              toast(res.message || t('btn_restore'), res.ok ? 'ok' : 'warn');
            } catch (_) { toast(t('err_request'), 'bad'); }
            finally { b.disabled = false; }
          });
        });
        snapList.querySelectorAll('[data-snap-del]').forEach((b) => {
          b.addEventListener('click', async () => {
            try {
              const res = await api('/api/backups/delete', { method: 'POST', body: { snapshot_id: b.dataset.snapDel } });
              if (res.backups) state.backups = res.backups;
              renderBackups();
            } catch (_) { toast(t('err_request'), 'bad'); }
          });
        });
      }
    }

    const vault = bk.cleanup_backups || [];
    if ($('vaultCountBadge')) $('vaultCountBadge').textContent = String(vault.length);
    const vaultList = $('cleanupBackupsList');
    if (vaultList) {
      if (!vault.length) {
        vaultList.innerHTML = `<div class="muted sm">${esc(t('empty_vault'))}</div>`;
      } else {
        vaultList.innerHTML = vault.map((v) => `
          <div class="list-row">
            <div class="row-main">
              <div class="row-title">
                <span>${esc(v.label)}</span>
                <span class="badge-pill">${esc(v.size_human)}</span>
                ${v.reverted ? `<span class="badge-pill ok">${esc(t('reverted_tag'))}</span>` : ''}
                ${v.purged ? `<span class="badge-pill">${esc(t('purged_tag'))}</span>` : ''}
              </div>
              <div class="muted sm">${esc(v.created_at)}</div>
            </div>
            <div class="row-actions">
              ${!v.reverted && !v.purged ? `<button type="button" class="btn-secondary sm" data-vault-restore="${esc(v.batch_id)}">${esc(t('btn_restore'))}</button>` : ''}
              ${!v.purged ? `<button type="button" class="btn-ghost sm" data-vault-purge="${esc(v.batch_id)}">${esc(t('btn_purge'))}</button>` : ''}
            </div>
          </div>`).join('');
        vaultList.querySelectorAll('[data-vault-restore]').forEach((b) => {
          b.addEventListener('click', async () => {
            try {
              const res = await api('/api/cleanup/restore', { method: 'POST', body: { batch_id: b.dataset.vaultRestore } });
              if (res.items) { state.cleanupItems = res.items; syncDefaultCleanupSelection(); renderCleanupList(); }
              if (res.backups) state.backups = res.backups;
              renderBackups();
              toast(res.message || t('btn_restore'), res.ok ? 'ok' : 'warn');
            } catch (_) { toast(t('err_request'), 'bad'); }
          });
        });
        vaultList.querySelectorAll('[data-vault-purge]').forEach((b) => {
          b.addEventListener('click', async () => {
            try {
              const res = await api('/api/cleanup/purge', { method: 'POST', body: { batch_id: b.dataset.vaultPurge } });
              if (res.backups) state.backups = res.backups;
              renderBackups();
              toast(res.message || t('btn_purge'), res.ok ? 'ok' : 'warn');
            } catch (_) { toast(t('err_request'), 'bad'); }
          });
        });
      }
    }
    renderRestoreOriginalVisibility();
  }

  // ==================== TOOLS STAGE ====================
  async function loadToolView(tool, force = false) {
    state.activeTool = tool;
    document.querySelectorAll('#toolsSubTabs .tab-btn').forEach((b) => {
      b.classList.toggle('active', b.dataset.tool === tool);
    });
    const stage = $('toolStageContent');
    if (!stage) return;

    if (tool === 'specs') {
      renderSpecsTool(stage);
      return;
    }

    if (!force && state.toolsCache[tool]) {
      renderToolFromCache(tool, stage);
      return;
    }

    stage.innerHTML = `<div class="muted">${esc(t('loading'))}</div>`;
    try {
      let data = null;
      if (tool === 'stutter') data = await api(`/api/tools/stutter?hours=${state.stutterHours}`);
      else if (tool === 'startup') data = await api('/api/tools/startup');
      else if (tool === 'uninstaller') data = await api(`/api/tools/uninstaller?source=${encodeURIComponent(state.uninstSource)}`);
      else if (tool === 'thermal') data = await api('/api/tools/thermal');
      else if (tool === 'drivers') data = await api('/api/tools/drivers');
      else if (tool === 'integrity') data = await api('/api/tools/integrity');
      else if (tool === 'bloat') data = await api('/api/tools/bloatware');
      else if (tool === 'optimizer') data = await api(`/api/tools/optimizer?profile=${encodeURIComponent(state.optProfile)}`);
      state.toolsCache[tool] = data;
      renderToolFromCache(tool, stage);
    } catch (_) {
      stage.innerHTML = `<div class="muted">${esc(t('err_request'))}</div>`;
    }
  }

  function renderToolFromCache(tool, stage) {
    const data = state.toolsCache[tool];
    if (!data) return;
    if (tool === 'stutter') renderStutterTool(stage, data);
    else if (tool === 'startup') renderStartupTool(stage, data);
    else if (tool === 'uninstaller') renderUninstallerTool(stage, data);
    else if (tool === 'thermal') renderThermalTool(stage, data);
    else if (tool === 'drivers') renderDriversTool(stage, data);
    else if (tool === 'integrity') renderIntegrityTool(stage, data);
    else if (tool === 'bloat') renderBloatTool(stage, data);
    else if (tool === 'optimizer') renderOptimizerTool(stage, data);
  }

  function handleActionKind(actionKind, alertObj = null) {
    if (!actionKind) return;
    if (actionKind === 'inspect_anomaly' || actionKind === 'open_health_modal') {
      if (alertObj) openAnomalyInspectModal(alertObj);
      else openFixPlanModal();
    } else if (actionKind.startsWith('open_tool:')) {
      navigateTo('tools', actionKind.slice(10));
    } else if (actionKind.startsWith('nav:')) {
      navigateTo(actionKind.slice(4));
    } else if (actionKind.startsWith('run_capsule:')) {
      navigateTo('home');
      openModeConfirmModal(actionKind.slice(12));
    }
  }

  function diagnoseAnomaly(alertObj, captured, liveRows) {
    const isRam = alertObj.kind === 'ram_pressure';
    const rows = (captured && captured.length) ? captured : (liveRows || []);
    const liveTop = (liveRows && liveRows.length) ? liveRows[0] : null;
    const prim = rows[0] || null;
    const primName = alertObj.primary_culprit || prim?.name || '';
    const primLow = primName.toLowerCase();
    const primPct = Math.round(prim?.cpu_pct ?? liveTop?.cpu_pct ?? 0);
    const primMb = Math.round(prim?.ram_mb ?? liveTop?.ram_mb ?? 0);
    const peakPct = Math.round(alertObj.peak_pct ?? (isRam ? 90 : 95));
    const fgApp = alertObj.foreground_app || '';
    const inGame = Boolean(alertObj.in_game);
    const topBg = alertObj.top_bg_culprit || null;
    const bgName = topBg?.name || '';
    const bgPct = Math.round(topBg?.cpu_pct ?? 0);
    const cooldownMin = isRam ? (inGame ? 45 : 20) : (inGame && !bgName ? 45 : inGame ? 30 : 20);

    const hasAny = (s, list) => list.some((p) => s === p || s.startsWith(p));
    const isGameExe = (s) => hasAny(s, [
      'cs2', 'csgo', 'valorant', 'league of legends', 'dota2', 'fortnite', 'r5apex',
      'tslgame', 'gta5', 'cyberpunk2077', 'eldenring', 'overwatch', 'cod.exe',
      'modernwarfare', 'blackops6', 'rustclient', 'bg3', 'witcher3', 'rdr2',
      'helldivers2', 'warframe', 'destiny2', 'rocketleague', 'fc24', 'fc25',
      'forzahorizon', 'rainbowsix', 'escapefromtarkov', 'deadlock', 'marvel-win64',
    ]);
    const isHeavyExe = (s) => hasAny(s, [
      'resolve', 'davinci', 'adobe premiere', 'afterfx', 'blender', 'handbrake',
      'ffmpeg', 'cinema 4d', 'maya', '3dsmax', 'houdini', 'unrealeditor', 'unity',
      'capcut', 'vegas', 'cargo', 'rustc', 'cl.exe', 'msbuild', 'javac', 'gradle',
      'devenv', 'code.exe', 'node.exe', 'python', 'ollama', 'lm studio',
    ]);
    const isBrowser = (s) => hasAny(s, [
      'chrome', 'msedge', 'brave', 'opera', 'vivaldi', 'firefox',
    ]);
    const isLauncher = (s) => hasAny(s, [
      'steamwebhelper', 'epicwebhelper', 'epicgameslauncher', 'battle.net',
      'eadesktop', 'eabackgroundservice', 'ubisoftconnect', 'upc.exe',
      'overwolf', 'galaxyclient', 'riotclient',
    ]);
    const isCloud = (s) => hasAny(s, ['onedrive', 'dropbox', 'googledrivefs']);
    const isVoice = (s) => hasAny(s, ['discord', 'obs64', 'obs32', 'streamlabs', 'nvidia broadcast', 'teamspeak']);
    const isDefender = (s) => hasAny(s, ['msmpeng', 'mpcmdrun', 'nissrv', 'securityhealth']);
    const isUpdate = (s) => hasAny(s, ['tiworker', 'trustedinstaller', 'wuauclt', 'usoclient', 'musnotifyicon', 'mousocoreworker', 'sedlauncher']);
    const isSearch = (s) => hasAny(s, ['searchindexer', 'searchhost', 'searchapp']);
    const isSys = (s) => hasAny(s, ['svchost', 'wmiprvse', 'system', 'ntoskrnl', 'dwm', 'audiodg', 'runtimebroker', 'compattelrunner', 'csrss', 'lsass', 'services']);

    if (isRam) {
      return {
        tone: 'warn',
        cooldownMin,
        why: t('anom_d_ram_why', { app: primName || 'Windows', mb: primMb, pct: peakPct }),
        steps: [t('anom_d_ram_s1'), t('anom_d_ram_s2')],
        primaryAction: { action: 'trim_ram', exclude_app: fgApp, label: t('anom_btn_trim_ram') },
        snoozeTarget: primName,
      };
    }

    if (inGame && bgName) {
      const bgRow = rows.find((r) => r.name && r.name.toLowerCase() === bgName.toLowerCase());
      const bgProt = Boolean(bgRow?.protected) || isDefender(bgName.toLowerCase()) || isSys(bgName.toLowerCase());
      const gameLabel = fgApp || primName || 'Game';
      return {
        tone: 'bad',
        cooldownMin,
        why: t('anom_d_game_bg_why', { bg: bgName, bgPct, app: gameLabel }),
        steps: [t('anom_d_game_bg_s1', { bg: bgName, app: gameLabel }), t('anom_d_game_bg_s2', { bg: bgName })],
        primaryAction: bgProt
          ? { action: 'throttle_all_bg', exclude_app: gameLabel, label: t('anom_btn_lighten_bg', { app: gameLabel }) }
          : { action: 'throttle_proc', process_name: bgName, label: t('anom_btn_throttle_proc', { name: bgName }) },
        snoozeTarget: bgName,
      };
    }

    if (!primName || (primPct < 8 && (!liveTop || liveTop.cpu_pct < 10))) {
      return {
        tone: 'ok',
        cooldownMin,
        why: t('anom_d_clean_why'),
        steps: [t('anom_d_clean_s1')],
        primaryAction: { action: 'throttle_all_bg', exclude_app: fgApp, label: t('anom_btn_ecoqos') },
        snoozeTarget: primName,
      };
    }

    if (inGame || isGameExe(primLow)) {
      const gameLabel = isGameExe(primLow) ? primName : (fgApp || primName);
      return {
        tone: 'ok',
        cooldownMin: 45,
        why: t('anom_d_game_why', { app: gameLabel, pct: primPct }),
        steps: [t('anom_d_game_s1', { app: gameLabel }), t('anom_d_game_s2')],
        primaryAction: { action: 'throttle_all_bg', exclude_app: gameLabel, label: t('anom_btn_lighten_bg', { app: gameLabel }) },
        snoozeTarget: gameLabel,
      };
    }

    if (isDefender(primLow)) {
      return { tone: 'warn', cooldownMin, why: t('anom_d_defender_why', { app: primName, pct: primPct }), steps: [t('anom_d_defender_s1')], primaryAction: null, snoozeTarget: primName };
    }
    if (isUpdate(primLow)) {
      return { tone: 'warn', cooldownMin, why: t('anom_d_update_why', { app: primName, pct: primPct }), steps: [t('anom_d_update_s1')], primaryAction: null, snoozeTarget: primName };
    }
    if (isSearch(primLow)) {
      const canThrottle = !primLow.startsWith('searchindexer');
      return {
        tone: 'warn',
        cooldownMin,
        why: t('anom_d_search_why', { app: primName, pct: primPct }),
        steps: [t('anom_d_search_s1')],
        primaryAction: canThrottle ? { action: 'throttle_proc', process_name: primName, label: t('anom_btn_throttle_proc', { name: primName }) } : null,
        snoozeTarget: primName,
      };
    }
    if (isBrowser(primLow)) {
      return {
        tone: 'warn',
        cooldownMin,
        why: t('anom_d_browser_why', { app: primName, pct: primPct }),
        steps: [t('anom_d_browser_s1', { app: primName }), t('anom_d_browser_s2')],
        primaryAction: { action: 'throttle_proc', process_name: primName, label: t('anom_btn_throttle_proc', { name: primName }) },
        snoozeTarget: primName,
      };
    }
    if (isLauncher(primLow)) {
      return {
        tone: 'warn',
        cooldownMin,
        why: t('anom_d_launcher_why', { app: primName, pct: primPct }),
        steps: [t('anom_d_launcher_s1', { app: primName }), t('anom_d_launcher_s2')],
        primaryAction: { action: 'throttle_proc', process_name: primName, label: t('anom_btn_throttle_proc', { name: primName }) },
        snoozeTarget: primName,
      };
    }
    if (isCloud(primLow)) {
      return {
        tone: 'warn',
        cooldownMin,
        why: t('anom_d_cloud_why', { app: primName, pct: primPct }),
        steps: [t('anom_d_cloud_s1', { app: primName })],
        primaryAction: { action: 'throttle_proc', process_name: primName, label: t('anom_btn_throttle_proc', { name: primName }) },
        snoozeTarget: primName,
      };
    }
    if (isVoice(primLow)) {
      return { tone: 'warn', cooldownMin, why: t('anom_d_voice_why', { app: primName, pct: primPct }), steps: [t('anom_d_voice_s1', { app: primName })], primaryAction: null, snoozeTarget: primName };
    }
    if (isHeavyExe(primLow)) {
      return {
        tone: 'ok',
        cooldownMin: 30,
        why: t('anom_d_heavy_why', { app: primName, pct: primPct }),
        steps: [t('anom_d_heavy_s1', { app: primName })],
        primaryAction: { action: 'throttle_all_bg', exclude_app: primName, label: t('anom_btn_lighten_bg', { app: primName }) },
        snoozeTarget: primName,
      };
    }
    if (isSys(primLow) || prim?.protected) {
      return { tone: 'warn', cooldownMin, why: t('anom_d_sys_why', { app: primName, pct: primPct }), steps: [t('anom_d_sys_s1')], primaryAction: null, snoozeTarget: primName };
    }
    return {
      tone: 'bad',
      cooldownMin,
      why: t('anom_d_app_why', { app: primName, pct: primPct }),
      steps: [t('anom_d_app_s1', { app: primName }), t('anom_d_app_s2', { app: primName })],
      primaryAction: { action: 'throttle_proc', process_name: primName, label: t('anom_btn_throttle_proc', { name: primName }) },
      snoozeTarget: primName,
    };
  }

  async function openAnomalyInspectModal(alertObj) {
    const dlg = $('aiModal');
    if (!dlg) return;
    const isRam = alertObj.kind === 'ram_pressure';
    $('aiModalTitle').textContent = alertObj.title || t('fix_modal_title');
    $('aiModalSub').textContent = `${alertObj.timestamp || ''} • ${alertObj.message || ''}`;
    $('aiModalScore').textContent = alertObj.metric_badge || '—';
    $('aiModalRunBtn').classList.add('hidden');

    const captured = Array.isArray(alertObj.culprits) ? alertObj.culprits : [];
    const throttledSet = new Set();
    let liveRows = null;
    let bannerState = null;

    const markThrottled = (rows) => {
      if (!Array.isArray(rows)) return;
      rows.forEach((r) => { if (r.throttled && r.name) throttledSet.add(r.name.toLowerCase()); });
    };
    markThrottled(captured);

    const renderProcRows = (rows, focusRam) => {
      if (!rows || !rows.length) return `<div class="muted sm">${esc(t('anom_no_culprits'))}</div>`;
      return `<div class="clean-list">${rows.slice(0, 6).map((p) => {
        const cpuTxt = state.lang === 'tr' ? `CPU %${p.cpu_pct}` : `CPU ${p.cpu_pct}%`;
        const ramTxt = `${Math.round(p.ram_mb || 0)} MB`;
        const primary = focusRam ? ramTxt : cpuTxt;
        const secondary = focusRam ? cpuTxt : ramTxt;
        const badgeCls = (!focusRam && p.cpu_pct >= 30) || (focusRam && p.ram_mb >= 1500) ? 'bad' : (!focusRam && p.cpu_pct >= 12) ? 'warn' : 'blue';
        const isThrot = Boolean(p.throttled) || throttledSet.has(String(p.name || '').toLowerCase());
        let ctrlHtml = '';
        if (!focusRam) {
          if (p.protected) {
            ctrlHtml = `<span class="anom-row-chip">${esc(t('anom_tag_protected'))}</span>`;
          } else if (isThrot) {
            ctrlHtml = `<span class="anom-row-chip is-done">${esc(t('anom_tag_throttled'))}</span>`;
          } else if (p.cpu_pct >= 2) {
            ctrlHtml = `<button type="button" class="btn-secondary anom-row-btn" data-throttle-proc="${esc(p.name)}">${esc(t('anom_btn_throttle'))}</button>`;
          }
        }
        return `
          <div class="list-row" style="padding:7px 10px;gap:8px;">
            <div class="row-title" style="flex:1;min-width:0;">
              <strong>${esc(p.name)}</strong>
              ${p.count > 1 ? `<span class="muted sm">×${p.count}</span>` : ''}
              <span class="muted sm">• ${esc(secondary)}</span>
            </div>
            ${ctrlHtml}
            <span class="badge-pill ${badgeCls}">${esc(primary)}</span>
          </div>`;
      }).join('')}</div>`;
    };

    const runFixAction = async (payload, triggerBtn) => {
      if (triggerBtn) triggerBtn.disabled = true;
      try {
        const res = await api('/api/anomalies/fix', { method: 'POST', body: payload });
        if (res.ecoqos) state.ecoqos = res.ecoqos;
        let msg = res.message || '';
        let tone = res.ok ? 'ok' : 'warn';
        let canRevert = false;
        if (payload.action === 'throttle_proc') {
          if (res.ok) {
            throttledSet.add(String(payload.process_name || '').toLowerCase());
            msg = t('anom_fix_throttled_ok', { name: payload.process_name, n: res.count || 1 });
            canRevert = true;
          } else if (res.protected) {
            msg = t('anom_fix_protected', { name: payload.process_name });
          } else {
            msg = t('anom_fix_throttled_fail', { name: payload.process_name });
          }
        } else if (payload.action === 'throttle_all_bg') {
          if (res.ok) {
            msg = res.message || t('anom_ecoqos_done');
            canRevert = true;
          } else {
            msg = t('anom_fix_bg_none');
          }
        } else if (payload.action === 'trim_ram') {
          msg = res.ok
            ? t('anom_fix_ram_ok', { n: res.count || 0, mb: Math.round(res.freed_mb || 0) })
            : t('anom_fix_ram_none');
        } else if (payload.action === 'revert_ecoqos') {
          throttledSet.clear();
          msg = t('anom_fix_reverted', { n: res.count || 0 });
          tone = 'ok';
        }
        bannerState = { msg, tone, canRevert };
        toast(msg, tone);
        renderAll();
        if (res.ok) {
          setTimeout(async () => {
            if (!dlg.open) return;
            try {
              const live = await api('/api/tools/live-processes');
              liveRows = isRam ? (live.top_ram || []) : (live.top_cpu || []);
              markThrottled(liveRows);
              renderAll();
            } catch (_) {}
          }, 800);
        }
      } catch (_) {
        toast(t('err_request'), 'bad');
        if (triggerBtn) triggerBtn.disabled = false;
      }
    };

    const renderAll = () => {
      const diag = diagnoseAnomaly(alertObj, captured, liveRows);
      const liveHtml = liveRows === null
        ? `<div class="muted sm">${esc(t('loading'))}</div>`
        : renderProcRows(liveRows, isRam);
      const bannerHtml = bannerState ? `
        <div class="anom-fix-banner is-${bannerState.tone}">
          <span>${esc(bannerState.msg)}</span>
          ${bannerState.canRevert ? `<button type="button" class="btn-ghost sm" id="anomRevertBtn">${esc(t('anom_btn_revert_eco'))}</button>` : ''}
        </div>` : '';
      const primActHtml = diag.primaryAction
        ? `<button type="button" class="btn-primary sm" id="anomPrimaryFixBtn">${esc(diag.primaryAction.label)}</button>`
        : '';
      const showSecBg = !isRam && (!diag.primaryAction || diag.primaryAction.action === 'throttle_proc');
      const secBgHtml = showSecBg
        ? `<button type="button" class="btn-secondary sm" id="anomEcoQosBtn">${esc(t('anom_btn_ecoqos'))}</button>`
        : '';

      $('aiModalStream').innerHTML = `
        <div class="stack-md">
          ${bannerHtml}
          <div class="info-block anom-diag-card is-${diag.tone}">
            <div class="row-title" style="justify-content:space-between;gap:8px;">
              <strong>${esc(t('anom_diag_title'))}</strong>
              <span class="anom-cooldown-note">${esc(t('anom_cooldown_note', { min: diag.cooldownMin }))}</span>
            </div>
            <div style="margin-top:6px;line-height:1.45;">${esc(diag.why)}</div>
            <ul class="clean-bullets" style="margin-top:6px;">${diag.steps.map((x) => `<li>${esc(x)}</li>`).join('')}</ul>
            <div class="row-inline" style="margin-top:10px;flex-wrap:wrap;gap:6px;">
              ${primActHtml}
              ${secBgHtml}
              <button type="button" class="btn-secondary sm" id="anomSnoozeBtn">${esc(t('anom_btn_snooze'))}</button>
              <button type="button" class="btn-ghost sm" id="anomStartupBtn">${esc(t('anom_btn_startup'))}</button>
              <button type="button" class="btn-ghost sm" id="anomStutterBtn">${esc(t('anom_btn_stutter'))}</button>
            </div>
          </div>
          <div class="info-block">
            <strong>${esc(t('anom_captured_title'))}</strong>
            ${renderProcRows(captured, isRam)}
          </div>
          <div class="info-block">
            <strong>${esc(isRam ? t('anom_live_ram_title') : t('anom_live_cpu_title'))}</strong>
            ${liveHtml}
          </div>
        </div>`;

      const pBtn = $('anomPrimaryFixBtn');
      if (pBtn && diag.primaryAction) {
        pBtn.addEventListener('click', () => runFixAction(diag.primaryAction, pBtn));
      }
      const ecoBtn = $('anomEcoQosBtn');
      if (ecoBtn) {
        ecoBtn.addEventListener('click', () => runFixAction({ action: 'throttle_all_bg', exclude_app: alertObj.foreground_app || '' }, ecoBtn));
      }
      const revBtn = $('anomRevertBtn');
      if (revBtn) {
        revBtn.addEventListener('click', () => runFixAction({ action: 'revert_ecoqos' }, revBtn));
      }
      const snzBtn = $('anomSnoozeBtn');
      if (snzBtn) {
        snzBtn.addEventListener('click', async () => {
          snzBtn.disabled = true;
          try {
            const target = diag.snoozeTarget || alertObj.primary_culprit || 'CPU';
            const res = await api('/api/anomalies/snooze', {
              method: 'POST',
              body: { kind: alertObj.kind || 'cpu_spike', culprit: diag.snoozeTarget || '', minutes: 60, alert_id: alertObj.alert_id || '' },
            });
            if (Array.isArray(res.anomalies)) { state.anomalies = res.anomalies; renderAnomalies(); }
            toast(t('anom_snoozed_toast', { target, min: 60 }), 'ok');
            dlg.close('');
          } catch (_) {
            toast(t('err_request'), 'bad');
            snzBtn.disabled = false;
          }
        });
      }
      $('aiModalStream').querySelectorAll('[data-throttle-proc]').forEach((btn) => {
        btn.addEventListener('click', () => runFixAction({ action: 'throttle_proc', process_name: btn.dataset.throttleProc }, btn));
      });
      if ($('anomStartupBtn')) {
        $('anomStartupBtn').addEventListener('click', () => { dlg.close(''); navigateTo('tools', 'startup'); });
      }
      if ($('anomStutterBtn')) {
        $('anomStutterBtn').addEventListener('click', () => { dlg.close(''); navigateTo('tools', 'stutter'); });
      }
    };

    renderAll();
    showModalSafe(dlg);

    try {
      const live = await api('/api/tools/live-processes');
      liveRows = isRam ? (live.top_ram || []) : (live.top_cpu || []);
      markThrottled(liveRows);
      renderAll();
    } catch (_) {
      liveRows = [];
      renderAll();
    }
  }

  // ---- Tool 1: Error Center (Clean, Scannable + Full 1-Click Diagnosis & Fix Modal) ----
  function buildIncidentFixOptions(inc) {
    const tr5 = (trTxt, enTxt, frTxt, ruTxt, zhTxt) => {
      if (state.lang === 'tr') return trTxt;
      if (state.lang === 'en') return enTxt;
      if (state.lang === 'fr') return frTxt;
      if (state.lang === 'ru') return ruTxt;
      if (state.lang === 'zh') return zhTxt;
      return window.__INC_EXTRA?.[state.lang]?.[enTxt] || enTxt;
    };
    const cat = String(inc.category || '').toLowerCase();
    const idLow = String(inc.incident_id || '').toLowerCase();
    const titleLow = String(inc.title || '').toLowerCase();
    const isGameBar = idLow.includes('gamebar') || titleLow.includes('game bar') || cat === 'gaming';
    const isVss = idLow.includes('vss');

    if (cat === 'gpu') {
      return [
        {
          id: 'open_drivers',
          checked: false,
          title: tr5(
            'Ekran Kartı Sürücüsünü Resmi Kaynaktan Kontrol Et',
            'Check GPU Driver from Official Vendor',
            'Vérifier le pilote GPU sur le site officiel',
            'Проверить драйвер видеокарты на официальном сайте',
            '前往官网检查显卡驱动程序',
          ),
          desc: tr5(
            'Sürücüler sekmesini açarak güncel NVIDIA/AMD/Intel sürücüsüne tek tıkla ulaşır.',
            'Opens Drivers to grab the latest official NVIDIA/AMD/Intel driver.',
            'Ouvre l’onglet Pilotes pour obtenir le dernier pilote officiel NVIDIA/AMD/Intel.',
            'Открывает раздел «Драйверы» для загрузки актуального драйвера NVIDIA/AMD/Intel.',
            '打开“驱动程序”页面，一键获取最新官方 NVIDIA/AMD/Intel 驱动。',
          ),
          safety: tr5('Salt-okunur inceleme', 'Read-only check', 'Vérification en lecture seule', 'Только чтение', '只读检查'),
        },
        {
          id: 'cooling_active',
          checked: true,
          title: tr5(
            'Windows Soğutma İlkesini Aktif Modda Tut',
            'Ensure Active Windows Cooling Policy',
            'Maintenir le refroidissement Windows en mode Actif',
            'Включить активную политику охлаждения Windows',
            '保持 Windows 主动散热策略',
          ),
          desc: tr5(
            'Isı kaynaklı GPU sürücü sıfırlamalarını (TDR) önlemeye yardımcı olur (BIOS fan eğrisini bozmaz).',
            'Helps prevent thermal GPU TDR resets without changing BIOS fan curves.',
            'Aide à éviter les réinitialisations TDR liées à la chaleur sans toucher aux courbes BIOS.',
            'Помогает предотвратить сбросы драйвера GPU (TDR) от перегрева, не меняя кривые BIOS.',
            '有助于防止因高温引发的显卡驱动重置 (TDR)，且不更改 BIOS 风扇曲线。',
          ),
          safety: tr5('%100 Geri Alınabilir', '100% Reversible', '100 % réversible', '100% обратимо', '100% 可恢复'),
        },
        {
          id: 'mode_gaming',
          checked: false,
          title: tr5(
            'Oyun Modu Onay Ekranını Aç',
            'Open Gaming Mode Confirmation',
            'Ouvrir la confirmation du mode Jeu',
            'Открыть подтверждение игрового режима',
            '打开游戏模式确认窗口',
          ),
          desc: tr5(
            'Oyun Modu, Game DVR kapatma ve EcoQoS ayarlarını onayınızla uygular.',
            'Lets you review and apply Game Mode, Game DVR off, and EcoQoS.',
            'Permet de vérifier et d’appliquer le mode Jeu, la désactivation de Game DVR et EcoQoS.',
            'Позволяет проверить и применить игровой режим, отключение Game DVR и EcoQoS.',
            '供您核对并应用游戏模式、关闭 Game DVR 与 EcoQoS 优化。',
          ),
          safety: tr5('Güç Planı varsayılan olarak kapalıdır', 'Power Plan is opt-in (unchecked)', 'Plan d’alimentation optionnel (décoché)', 'Схема питания отключена по умолчанию', '电源计划默认不勾选'),
        },
      ];
    }

    if (isGameBar) {
      return [
        {
          id: 'disable_game_dvr',
          checked: true,
          title: tr5(
            'Xbox Game DVR Arka Plan Kaydını Kapat',
            'Disable Xbox Game DVR Background Capture',
            'Désactiver la capture d’arrière-plan Xbox Game DVR',
            'Отключить фоновую запись Xbox Game DVR',
            '关闭 Xbox Game DVR 后台录制',
          ),
          desc: tr5(
            'Arka planda sürekli zaman aşımına düşen Xbox Game Bar döngüsünü tek tıkla durdurur.',
            'Stops the looping Xbox Game Bar background capture causing micro-stutters.',
            'Arrête la boucle de capture Xbox Game Bar responsable de micro-saccades.',
            'Останавливает зависающую фоновую запись Xbox Game Bar, вызывающую микрофризы.',
            '一键停止导致微卡顿的 Xbox Game Bar 后台录制循环。',
          ),
          safety: tr5('Otomatik yedekli • %100 Geri Alınabilir', 'Auto-backed up • 100% Reversible', 'Sauvegarde auto • 100 % réversible', 'Автобэкап • 100% обратимо', '自动备份 • 100% 可恢复'),
        },
        {
          id: 'ecoqos_apply',
          checked: true,
          title: tr5(
            'Arka Plan İşlemlerini EcoQoS ile Kısıtla',
            'Throttle Background Helpers via EcoQoS',
            'Limiter les assistants d’arrière-plan via EcoQoS',
            'Ограничить фоновые процессы через EcoQoS',
            '通过 EcoQoS 限制后台辅助进程',
          ),
          desc: tr5(
            'Oyun sırasında boşta bekleyen yardımcı uygulamaların CPU önceliğini güvenle düşürür.',
            'Lowers CPU priority of idle background helpers without closing apps.',
            'Abaisse la priorité CPU des assistants inactifs sans fermer vos applications.',
            'Снижает приоритет ЦП простаивающих фоновых служб без закрытия программ.',
            '在不关闭应用的前提下安全降低闲置后台进程的 CPU 优先级。',
          ),
          safety: tr5('%100 Geri Alınabilir', '100% Reversible', '100 % réversible', '100% обратимо', '100% 可恢复'),
        },
        {
          id: 'mode_gaming',
          checked: false,
          title: tr5(
            'Oyun Modu Onay Ekranını Aç',
            'Open Gaming Mode Confirmation',
            'Ouvrir la confirmation du mode Jeu',
            'Открыть подтверждение игрового режима',
            '打开游戏模式确认窗口',
          ),
          desc: tr5(
            'Tüm oyun optimizasyonlarını tek tek seçerek uygular.',
            'Review and select all gaming optimizations.',
            'Vérifiez et sélectionnez toutes les optimisations de jeu.',
            'Проверьте и выберите все игровые оптимизации.',
            '逐项查看并选择所有游戏优化设置。',
          ),
          safety: tr5('Onaylı ve yedekli', 'Confirmed & backed up', 'Confirmé et sauvegardé', 'С подтверждением и копией', '需确认且自动备份'),
        },
      ];
    }

    if (cat === 'crash') {
      return [
        {
          id: 'sfc_verify',
          checked: true,
          title: tr5(
            'Windows Sistem Dosyalarını Doğrula (sfc /verifyonly)',
            'Verify Windows System Files (sfc /verifyonly)',
            'Vérifier les fichiers système Windows (sfc /verifyonly)',
            'Проверить системные файлы Windows (sfc /verifyonly)',
            '验证 Windows 系统文件 (sfc /verifyonly)',
          ),
          desc: tr5(
            'Uygulama çökmelerine yol açan eksik/bozuk sistem DLL dosyalarını salt-okunur denetler.',
            'Scans for corrupt or missing Windows DLLs in read-only mode.',
            'Recherche les DLL Windows manquantes ou endommagées en lecture seule.',
            'Проверяет наличие повреждённых или отсутствующих системных DLL в режиме чтения.',
            '以只读模式扫描可能导致程序崩溃的缺失或损坏系统 DLL。',
          ),
          safety: tr5('Salt-okunur doğrulama • sıfır risk', 'Read-only check • zero risk', 'Lecture seule • zéro risque', 'Только чтение • без риска', '只读检查 • 零风险'),
        },
        {
          id: 'ram_trim',
          checked: true,
          title: tr5(
            'Arka Plan Bellek (RAM) Baskısını Rahatlat',
            'Trim Background RAM Pressure',
            'Alléger la pression mémoire (RAM) d’arrière-plan',
            'Снизить нагрузку на фоновую память (ОЗУ)',
            '缓解后台内存 (RAM) 压力',
          ),
          desc: tr5(
            'Bellek kaynaklı çökmeleri azaltmak için arka plan süreçlerinin belleğini güvenle sıkıştırır.',
            'Safely trims standby memory of background processes without closing apps.',
            'Réduit en toute sécurité la mémoire en veille sans fermer vos applications.',
            'Безопасно сжимает резервную память фоновых процессов без закрытия программ.',
            '安全压缩后台进程的备用内存，减少因内存不足引起的崩溃。',
          ),
          safety: tr5('Uygulamaları kapatmaz • %100 güvenli', 'Does not close apps • 100% safe', 'Ne ferme aucune appli • 100 % sûr', 'Не закрывает программы • 100% безопасно', '不关闭程序 • 100% 安全'),
        },
        {
          id: 'open_drivers',
          checked: false,
          title: tr5(
            'Donanım Sürücülerini Kontrol Et',
            'Check Hardware Drivers',
            'Vérifier les pilotes matériels',
            'Проверить драйверы оборудования',
            '检查硬件驱动程序',
          ),
          desc: tr5(
            'Sürücü çakışması ihtimaline karşı Sürücüler sekmesini açar.',
            'Opens Drivers to check for outdated drivers.',
            'Ouvre l’onglet Pilotes pour repérer les pilotes obsolètes.',
            'Открывает раздел «Драйверы» для поиска устаревших версий.',
            '打开“驱动程序”以排查过时或冲突的驱动。',
          ),
          safety: tr5('Salt-okunur inceleme', 'Read-only check', 'Vérification en lecture seule', 'Только чтение', '只读检查'),
        },
      ];
    }

    if (cat === 'network') {
      return [
        {
          id: 'flush_dns',
          checked: true,
          title: tr5(
            'Windows DNS Önbelleğini Temizle',
            'Flush Windows DNS Cache',
            'Vider le cache DNS Windows',
            'Очистить кэш DNS Windows',
            '刷新 Windows DNS 缓存',
          ),
          desc: tr5(
            'Zaman aşımına uğrayan eski DNS kayıtlarını sıfırlayarak taze bağlantı sağlar.',
            'Clears stale timed-out DNS records immediately.',
            'Efface immédiatement les anciens enregistrements DNS expirés.',
            'Мгновенно очищает устаревшие и зависшие DNS-записи.',
            '立即清除过期超时的旧 DNS 记录，恢复顺畅解析。',
          ),
          safety: tr5('Anlık ve %100 güvenli', 'Instant & 100% safe', 'Instantané et 100 % sûr', 'Мгновенно и 100% безопасно', '即时生效 • 100% 安全'),
        },
        {
          id: 'open_dns',
          checked: false,
          title: tr5(
            'Akıllı DNS & Ping Sıralamasını Aç',
            'Open Smart DNS & Ping Ranking',
            'Ouvrir DNS intelligent et classement ping',
            'Открыть Умный DNS и рейтинг пинга',
            '打开智能 DNS 与延迟排行',
          ),
          desc: tr5(
            'En hızlı DNS sunucusunu canlı ms ile sıralayıp tek tıkla uygular.',
            'Benchmarks DNS servers and applies the fastest one.',
            'Mesure la latence des serveurs DNS et applique le plus rapide.',
            'Измеряет пинг DNS-серверов и применяет самый быстрый.',
            '实时测速各 DNS 服务器并一键应用最快节点。',
          ),
          safety: tr5('Değişiklik öncesi DNS yedeği alınır', 'DNS backup saved automatically', 'Sauvegarde DNS automatique', 'Автоматическое сохранение DNS', '更改前自动备份原 DNS'),
        },
        {
          id: 'low_latency',
          checked: false,
          title: tr5(
            'TCP/IP Düşük Gecikme Modunu Uygula',
            'Apply TCP/IP Low-Latency Mode',
            'Appliquer le mode faible latence TCP/IP',
            'Применить режим низкой задержки TCP/IP',
            '启用 TCP/IP 低延迟模式',
          ),
          desc: tr5(
            'Nagle/ACK gecikmesini ve MMCSS ağ kısıtlamasını optimize eder.',
            'Optimizes TcpAckFrequency, TCPNoDelay, and MMCSS throttling.',
            'Optimise TcpAckFrequency, TCPNoDelay et la limitation réseau MMCSS.',
            'Оптимизирует TcpAckFrequency, TCPNoDelay и сетевой троттлинг MMCSS.',
            '优化 TcpAckFrequency、TCPNoDelay 与 MMCSS 网络限流。',
          ),
          safety: tr5('Otomatik yedekli • %100 Geri Alınabilir', 'Auto-backed up • 100% Reversible', 'Sauvegarde auto • 100 % réversible', 'Автобэкап • 100% обратимо', '自动备份 • 100% 可恢复'),
        },
      ];
    }

    if (cat === 'disk' || isVss) {
      return [
        {
          id: 'open_cleanup',
          checked: true,
          title: tr5(
            'Depolama ve Disk Temizliğini Aç',
            'Open Storage & Cleanup Center',
            'Ouvrir Stockage et nettoyage',
            'Открыть Хранилище и очистку',
            '打开存储与清理中心',
          ),
          desc: tr5(
            'SSD boş alanını artırarak disk yazma takılmalarını ve VSS hatalarını azaltır.',
            'Frees SSD space to prevent write queue stalls and VSS errors.',
            'Libère de l’espace SSD pour réduire les blocages d’écriture et erreurs VSS.',
            'Освобождает место на SSD, снижая задержки записи и ошибки VSS.',
            '释放 SSD 空间以减少写入卡顿与 VSS 卷影错误。',
          ),
          safety: tr5('Yedekli / Geri Dönüşüm Kutusu', 'Reversible / Recycle Bin', 'Réversible / Corbeille', 'Обратимо / Корзина', '可还原 / 回收站'),
        },
        {
          id: 'sfc_verify',
          checked: false,
          title: tr5(
            'Sistem Dosyalarını Doğrula (sfc /verifyonly)',
            'Verify System Files (sfc /verifyonly)',
            'Vérifier les fichiers système (sfc /verifyonly)',
            'Проверить системные файлы (sfc /verifyonly)',
            '验证系统文件 (sfc /verifyonly)',
          ),
          desc: tr5(
            'Disk hatası kaynaklı sistem dosyası bozulmalarını salt-okunur kontrol eder.',
            'Checks if disk errors damaged system files.',
            'Vérifie si des erreurs disque ont endommagé des fichiers système.',
            'Проверяет, не повредили ли ошибки диска системные файлы.',
            '以只读模式检查磁盘错误是否损坏了系统文件。',
          ),
          safety: tr5('Salt-okunur doğrulama', 'Read-only verification', 'Vérification en lecture seule', 'Только чтение', '只读检查'),
        },
      ];
    }

    if (cat === 'power' || cat === 'thermal') {
      return [
        {
          id: 'cooling_active',
          checked: true,
          title: tr5(
            'Windows Soğutma İlkesini Aktif Modda Tut',
            'Ensure Active Windows Cooling Policy',
            'Maintenir le refroidissement Windows en mode Actif',
            'Включить активную политику охлаждения Windows',
            '保持 Windows 主动散热策略',
          ),
          desc: tr5(
            'Aşırı ısınma kaynaklı frekans düşüşlerini önlemeye yardımcı olur.',
            'Helps prevent heat-induced throttling and shutdowns.',
            'Aide à éviter le bridage thermique et les arrêts brutaux.',
            'Помогает предотвратить троттлинг и отключения из-за перегрева.',
            '有助于防止因过热导致的降频或意外关机。',
          ),
          safety: tr5('%100 Geri Alınabilir', '100% Reversible', '100 % réversible', '100% обратимо', '100% 可恢复'),
        },
        {
          id: 'open_thermal',
          checked: false,
          title: tr5(
            'Canlı Sıcaklık Sensörlerini Aç',
            'Open Live Temperature Sensors',
            'Ouvrir les capteurs de température en direct',
            'Открыть датчики температуры',
            '打开实时温度传感器',
          ),
          desc: tr5(
            'CPU, GPU ve anakart sıcaklıklarını anlık kontrol etmenizi sağlar.',
            'Check live CPU, GPU, and motherboard temps.',
            'Permet de surveiller en direct les températures CPU, GPU et carte mère.',
            'Показывает текущие температуры ЦП, видеокарты и материнской платы.',
            '实时查看 CPU、GPU 与主板温度读数。',
          ),
          safety: tr5('Salt-okunur izleme', 'Read-only monitoring', 'Surveillance en lecture seule', 'Только чтение', '只读监测'),
        },
        {
          id: 'sfc_verify',
          checked: false,
          title: tr5(
            'Sistem Dosyalarını Doğrula (sfc /verifyonly)',
            'Verify System Files (sfc /verifyonly)',
            'Vérifier les fichiers système (sfc /verifyonly)',
            'Проверить системные файлы (sfc /verifyonly)',
            '验证系统文件 (sfc /verifyonly)',
          ),
          desc: tr5(
            'Ani kapanma sonrası sistem dosyalarını salt-okunur kontrol eder.',
            'Checks OS files after unexpected shutdowns.',
            'Vérifie les fichiers système après un arrêt inattendu.',
            'Проверяет файлы ОС после внезапного выключения.',
            '在意外断电或重启后检查操作系统文件完整性。',
          ),
          safety: tr5('Salt-okunur doğrulama', 'Read-only verification', 'Vérification en lecture seule', 'Только чтение', '只读检查'),
        },
      ];
    }

    // Default: Background Services / DCOM
    return [
      {
        id: 'ecoqos_apply',
        checked: true,
        title: tr5(
          'Arka Plan Yardımcılarını EcoQoS ile Kısıtla',
          'Throttle Background Helpers via EcoQoS',
          'Limiter les assistants d’arrière-plan via EcoQoS',
          'Ограничить фоновые службы через EcoQoS',
          '通过 EcoQoS 限制后台辅助进程',
        ),
        desc: tr5(
          'Hata veren veya yoğun çalışan arka plan yardımcılarının CPU önceliğini güvenle düşürür.',
          'Safely lowers CPU priority of noisy background helpers.',
          'Abaisse en toute sécurité la priorité CPU des assistants d’arrière-plan bruyants.',
          'Безопасно снижает приоритет ЦП нагружающих фоновых процессов.',
          '安全降低频繁报错或高占用后台辅助进程的 CPU 优先级。',
        ),
        safety: tr5('%100 Geri Alınabilir', '100% Reversible', '100 % réversible', '100% обратимо', '100% 可恢复'),
      },
      {
        id: 'open_startup',
        checked: false,
        title: tr5(
          'Başlangıç Uygulamaları ve Görevleri Aç',
          'Open Startup Apps & Scheduled Tasks',
          'Ouvrir Applications au démarrage et tâches planifiées',
          'Открыть Автозагрузку и планировщик задач',
          '打开启动应用与计划任务',
        ),
        desc: tr5(
          'Hata veren güncelleme görevini (ör. GoogleUpdater vb.) tek tıkla devre dışı bırakmanızı sağlar.',
          'Lets you disable failing background updater tasks in 1 click.',
          'Permet de désactiver en un clic les tâches de mise à jour défaillantes.',
          'Позволяет в 1 клик отключить сбоящие задачи обновления (например, GoogleUpdater).',
          '可一键禁用频繁出错的后台更新任务（如 GoogleUpdater 等）。',
        ),
        safety: tr5('Sistem dosyaları korumalıdır • yedekli', 'System entries protected • backed up', 'Entrées système protégées • sauvegardé', 'Системные записи защищены • с копией', '系统关键项受保护 • 自动备份'),
      },
      {
        id: 'open_bloat',
        checked: false,
        title: tr5(
          'Arka Plan Yükü ve Servisleri İncele',
          'Inspect Background Load & Services',
          'Inspecter la charge d’arrière-plan et les services',
          'Проверить фоновую нагрузку и службы',
          '检查后台负载与服务',
        ),
        desc: tr5(
          'Çalışan arka plan kümelerini ve bellek tüketimlerini gösterir.',
          'Shows active helper clusters and memory usage.',
          'Affiche les groupes d’assistants actifs et leur consommation mémoire.',
          'Показывает активные фоновые группы и потребление памяти.',
          '查看正在运行的后台进程组及其内存占用。',
        ),
        safety: tr5('Salt-okunur inceleme', 'Read-only check', 'Vérification en lecture seule', 'Только чтение', '只读检查'),
      },
    ];
  }

  function canonicalResolvedKey(item) {
    if (!item) return '';
    const incId = String(item.incident_id || '').trim();
    if (incId) return incId;
    const rawKey = String(item.key || item.title || '').trim();
    return rawKey.includes('::') ? rawKey.split('::')[0].trim() : rawKey;
  }
  function incidentResolvedKey(inc) {
    return canonicalResolvedKey(inc);
  }
  function isIncidentResolved(inc) {
    const k = incidentResolvedKey(inc);
    if (!k) return false;
    return (state.resolvedIncidents || []).some((r) => canonicalResolvedKey(r) === k);
  }
  const INC_ACTION_CATALOG = [
    { id: 'open_drivers_gpu', tr: 'Ekran Kartı Sürücüsünü Resmi Kaynaktan Kontrol Et', en: 'Check GPU Driver from Official Vendor', fr: 'Vérifier le pilote GPU sur le site officiel', ru: 'Проверить драйвер ГП на сайте производителя', zh: '从官网检查显卡驱动' },
    { id: 'cooling_active', tr: 'Windows Soğutma İlkesini Aktif Modda Tut', en: 'Ensure Active Windows Cooling Policy', fr: 'Maintenir le refroidissement Windows en mode Actif', ru: 'Включить активную политику охлаждения Windows', zh: '保持 Windows 主动散热策略' },
    { id: 'mode_gaming', tr: 'Oyun Modu Onay Ekranını Aç', en: 'Open Gaming Mode Confirmation', fr: 'Ouvrir la confirmation du Mode Jeu', ru: 'Открыть подтверждение Игрового режима', zh: '打开游戏模式确认窗口' },
    { id: 'disable_game_dvr', tr: 'Xbox Game DVR Arka Plan Kaydını Kapat', en: 'Disable Xbox Game DVR Background Capture', fr: 'Désactiver la capture en arrière-plan Xbox Game DVR', ru: 'Отключить фоновую запись Xbox Game DVR', zh: '关闭 Xbox Game DVR 后台录制' },
    { id: 'ecoqos_apply', tr: 'Arka Plan Yardımcılarını EcoQoS ile Kısıtla', alt: ['Arka Plan İşlemlerini EcoQoS ile Kısıtla'], en: 'Throttle Background Helpers via EcoQoS', fr: 'Limiter les assistants d’arrière-plan via EcoQoS', ru: 'Ограничить фоновые службы через EcoQoS', zh: '通过 EcoQoS 限制后台辅助进程' },
    { id: 'sfc_verify_win', tr: 'Windows Sistem Dosyalarını Doğrula (sfc /verifyonly)', en: 'Verify Windows System Files (sfc /verifyonly)', fr: 'Vérifier les fichiers système Windows (sfc /verifyonly)', ru: 'Проверить системные файлы Windows (sfc /verifyonly)', zh: '验证 Windows 系统文件 (sfc /verifyonly)' },
    { id: 'ram_trim', tr: 'Arka Plan Bellek (RAM) Baskısını Rahatlat', en: 'Trim Background RAM Pressure', fr: 'Alléger la pression mémoire (RAM) en arrière-plan', ru: 'Снизить нагрузку на фоновую ОЗУ', zh: '缓解后台内存 (RAM) 压力' },
    { id: 'open_drivers', tr: 'Donanım Sürücülerini Kontrol Et', en: 'Check Hardware Drivers', fr: 'Vérifier les pilotes matériels', ru: 'Проверить драйверы оборудования', zh: '检查硬件驱动程序' },
    { id: 'flush_dns', tr: 'Windows DNS Önbelleğini Temizle', en: 'Flush Windows DNS Cache', fr: 'Vider le cache DNS Windows', ru: 'Очистить кэш DNS Windows', zh: '刷新 Windows DNS 缓存' },
    { id: 'open_dns', tr: 'Akıllı DNS & Ping Sıralamasını Aç', en: 'Open Smart DNS & Ping Ranking', fr: 'Ouvrir le classement DNS intelligent et ping', ru: 'Открыть рейтинг Умного DNS и пинга', zh: '打开智能 DNS 与延迟排行' },
    { id: 'low_latency', tr: 'TCP/IP Düşük Gecikme Modunu Uygula', en: 'Apply TCP/IP Low-Latency Mode', fr: 'Appliquer le mode faible latence TCP/IP', ru: 'Применить режим низкой задержки TCP/IP', zh: '应用 TCP/IP 低延迟模式' },
    { id: 'open_cleanup', tr: 'Depolama ve Disk Temizliğini Aç', en: 'Open Storage & Cleanup Center', fr: 'Ouvrir le centre de stockage et nettoyage', ru: 'Открыть центр хранения и очистки', zh: '打开存储与磁盘清理中心' },
    { id: 'sfc_verify', tr: 'Sistem Dosyalarını Doğrula (sfc /verifyonly)', en: 'Verify System Files (sfc /verifyonly)', fr: 'Vérifier les fichiers système (sfc /verifyonly)', ru: 'Проверить системные файлы (sfc /verifyonly)', zh: '验证系统文件 (sfc /verifyonly)' },
    { id: 'open_thermal', tr: 'Canlı Sıcaklık Sensörlerini Aç', en: 'Open Live Temperature Sensors', fr: 'Ouvrir les capteurs de température en direct', ru: 'Открыть датчики температуры', zh: '打开实时温度传感器' },
    { id: 'open_startup', tr: 'Başlangıç Uygulamaları ve Görevleri Aç', en: 'Open Startup Apps & Scheduled Tasks', fr: 'Ouvrir Applications au démarrage et tâches planifiées', ru: 'Открыть Автозагрузку и планировщик задач', zh: '打开启动应用与计划任务' },
    { id: 'open_bloat', tr: 'Arka Plan Yükü ve Servisleri İncele', en: 'Inspect Background Load & Services', fr: 'Inspecter la charge d’arrière-plan et les services', ru: 'Проверить фоновую нагрузку и службы', zh: '检查后台负载与服务' },
  ];
  function formatIncActionLabel(entry) {
    if (!entry) return '';
    const l = state.lang;
    if (l === 'tr' || l === 'en' || l === 'fr' || l === 'ru' || l === 'zh') return entry[l] || entry.en;
    return window.__INC_EXTRA?.[l]?.[entry.en] || entry.en;
  }
  function localizeResolvedActionSummary(raw, actionIds) {
    if (Array.isArray(actionIds) && actionIds.length) {
      const mapped = actionIds
        .map((fid) => INC_ACTION_CATALOG.find((e) => e.id === fid))
        .filter(Boolean)
        .map(formatIncActionLabel);
      if (mapped.length === actionIds.length) return mapped.join(' — ');
    }
    const text = String(raw || '').trim();
    if (!text) return '';
    const parts = text.split(/\s*[•—]\s*/).filter(Boolean);
    return parts.map((part) => {
      const norm = part.trim();
      const found = INC_ACTION_CATALOG.find((e) => {
        if (e.tr === norm || e.en === norm || e.fr === norm || e.ru === norm || e.zh === norm) return true;
        if (e.alt && e.alt.includes(norm)) return true;
        const extras = window.__INC_EXTRA || {};
        return Object.values(extras).some((dict) => dict && dict[e.en] === norm);
      });
      return found ? formatIncActionLabel(found) : norm;
    }).join(' — ');
  }

  async function markIncidentResolved(inc, summaryText = '', actionIds = []) {
    const key = incidentResolvedKey(inc);
    const localEntry = {
      key,
      incident_id: key,
      title: inc.title || '',
      category_label: inc.category_label || '',
      last_seen: inc.last_seen || '',
      actions_summary: summaryText || '',
      action_ids: Array.isArray(actionIds) ? actionIds : [],
      resolved_at: new Date().toISOString().slice(0, 16).replace('T', ' '),
    };
    state.resolvedIncidents = [
      localEntry,
      ...(state.resolvedIncidents || []).filter((r) => canonicalResolvedKey(r) !== key),
    ];
    if (state.toolsCache.stutter) {
      state.toolsCache.stutter.resolved_incidents = state.resolvedIncidents;
    }
    try {
      const r = await api('/api/tools/stutter/resolve', {
        method: 'POST',
        body: localEntry,
      });
      if (Array.isArray(r.resolved_incidents)) {
        state.resolvedIncidents = r.resolved_incidents;
        if (state.toolsCache.stutter) {
          state.toolsCache.stutter.resolved_incidents = state.resolvedIncidents;
        }
      }
    } catch (_) {}
  }

  function openIncidentFixModal(inc) {
    const dlg = $('aiModal');
    const stream = $('aiModalStream');
    const runBtn = $('aiModalRunBtn');
    if (!dlg || !stream || !runBtn) return;

    const alreadyResolved = isIncidentResolved(inc);
    const sevLbl = alreadyResolved
      ? t('stutter_resolved_badge')
      : inc.severity === 'critical'
        ? t('stutter_sev_crit')
        : inc.severity === 'warn' ? t('stutter_sev_warn') : t('stutter_sev_info');
    const sevCls = alreadyResolved ? 'ok' : (inc.severity === 'critical' ? 'bad' : inc.severity === 'warn' ? 'warn' : 'blue');

    $('aiModalTitle').textContent = inc.title || t('tool_stutter');
    $('aiModalSub').textContent = `${inc.category_label} • ${inc.log_name} Event ${inc.event_id} • ×${inc.count} • ${inc.last_seen}`;
    $('aiModalScore').className = `badge-pill ${sevCls}`;
    $('aiModalScore').textContent = sevLbl;

    const options = buildIncidentFixOptions(inc);
    const samples = Array.isArray(inc.sample_messages) ? inc.sample_messages.filter(Boolean) : [];

    stream.innerHTML = `
      <div class="stack-md">
        <div class="info-block">
          <ul class="clean-bullets" style="margin:0;">
            <li><strong>${esc(t('stutter_cause'))}:</strong> ${esc(inc.plain_cause)}</li>
            <li><strong>${esc(t('stutter_fix'))}:</strong> ${esc(inc.fix_hint)}</li>
          </ul>
          ${samples.length ? `
            <details style="margin-top:8px;">
              <summary class="muted sm" style="cursor:pointer;">${esc(t('stutter_modal_raw_log', { n: samples.length }))}</summary>
              <pre class="diag-preview" style="margin-top:6px;max-height:140px;">${esc(samples.join('\n\n'))}</pre>
            </details>` : ''}
        </div>
        <div class="stack-sm">
          <strong>${esc(t('stutter_modal_fixes_title'))}</strong>
          ${options.map((o) => `
            <label class="dryrun-row" style="cursor:pointer;">
              <input type="checkbox" class="std-check inc-fix-chk" data-fix-id="${esc(o.id)}" ${o.checked ? 'checked' : ''}>
              <div class="row-main">
                <div class="row-title">
                  <span>${esc(o.title)}</span>
                  <span class="badge-pill ok">${esc(o.safety)}</span>
                </div>
                <div class="row-sub">${esc(o.desc)}</div>
              </div>
            </label>`).join('')}
        </div>
        <div class="stack-sm hidden" id="incFixResults"></div>
      </div>`;

    let appliedInSession = false;
    const syncBtn = () => {
      const n = stream.querySelectorAll('.inc-fix-chk:checked').length;
      if (appliedInSession) {
        appliedInSession = false;
        runBtn.className = 'btn-primary';
        runBtn.textContent = t('stutter_modal_apply');
      }
      runBtn.disabled = n === 0;
    };
    stream.querySelectorAll('.inc-fix-chk').forEach((c) => c.addEventListener('change', syncBtn));

    runBtn.className = 'btn-primary';
    runBtn.textContent = t('stutter_modal_apply');
    runBtn.classList.remove('hidden');
    syncBtn();

    runBtn.onclick = async () => {
      const chosen = Array.from(stream.querySelectorAll('.inc-fix-chk:checked')).map((c) => c.dataset.fixId);
      if (!chosen.length) return;
      runBtn.disabled = true;
      runBtn.textContent = t('stutter_modal_running');
      const resBox = $('incFixResults');
      if (resBox) { resBox.innerHTML = ''; resBox.classList.remove('hidden'); }

      let navTarget = null;
      let openModeId = null;
      let doneCount = 0;

      const pushLine = (ok, txt) => {
        if (!resBox) return;
        const row = document.createElement('div');
        row.className = `notice-bar ${ok ? 'ok' : 'warn'}`;
        row.textContent = `${ok ? '✓' : '⚠'} ${txt}`;
        resBox.appendChild(row);
      };

      for (const fid of chosen) {
        try {
          if (fid === 'sfc_verify') {
            const r = await api('/api/tools/sfc', { method: 'POST' });
            pushLine(Boolean(r.ok), r.message || 'sfc /verifyonly');
            doneCount += 1;
          } else if (fid === 'ram_trim') {
            const r = await api('/api/findings/execute', { method: 'POST', body: { rec_id: 'find_ram_high' } });
            if (r.backups) state.backups = r.backups;
            pushLine(Boolean(r.ok), r.message || 'RAM');
            doneCount += 1;
          } else if (fid === 'ecoqos_apply') {
            const r = await api('/api/ecoqos/apply', { method: 'POST', body: { capsule_id: 'error_center_fix' } });
            if (r.ecoqos) state.ecoqos = r.ecoqos;
            pushLine(Boolean(r.ok), r.message || 'EcoQoS');
            doneCount += 1;
          } else if (fid === 'disable_game_dvr') {
            const r = await api('/api/tools/optimizer/apply', { method: 'POST', body: { opt_id: 'ai_game_dvr' } });
            if (r.backups) state.backups = r.backups;
            pushLine(Boolean(r.ok), r.message || 'Game DVR');
            doneCount += 1;
          } else if (fid === 'flush_dns') {
            const r = await api('/api/dns/flush', { method: 'POST' });
            pushLine(Boolean(r.ok), r.message || 'DNS Flush');
            doneCount += 1;
          } else if (fid === 'low_latency') {
            const r = await api('/api/network/latency/apply', { method: 'POST' });
            if (r.backups) state.backups = r.backups;
            pushLine(Boolean(r.ok), r.message || 'TCP/IP');
            doneCount += 1;
          } else if (fid === 'cooling_active') {
            const r = await api('/api/tools/fan-profile', { method: 'POST', body: { profile: 'Otomatik' } });
            pushLine(Boolean(r.ok), r.message || 'Cooling');
            doneCount += 1;
          } else if (fid === 'open_drivers') {
            navTarget = ['tools', 'drivers'];
            doneCount += 1;
          } else if (fid === 'open_dns') {
            navTarget = ['dns', null];
            doneCount += 1;
          } else if (fid === 'open_cleanup') {
            navTarget = ['cleanup', null];
            doneCount += 1;
          } else if (fid === 'open_thermal') {
            navTarget = ['tools', 'thermal'];
            doneCount += 1;
          } else if (fid === 'open_startup') {
            navTarget = ['tools', 'startup'];
            doneCount += 1;
          } else if (fid === 'open_bloat') {
            navTarget = ['tools', 'bloat'];
            doneCount += 1;
          } else if (fid === 'mode_gaming') {
            openModeId = 'gaming';
            doneCount += 1;
          }
        } catch (_) {
          pushLine(false, t('err_request'));
        }
      }

      renderBackups();
      if (doneCount > 0) {
        const appliedTitles = chosen
          .map((fid) => (options.find((o) => o.id === fid) || {}).title || fid)
          .filter(Boolean)
          .join(' • ');
        await markIncidentResolved(inc, appliedTitles, chosen);
        appliedInSession = true;
        runBtn.className = 'btn-secondary';
        runBtn.textContent = t('stutter_modal_applied');
        runBtn.disabled = true;
        $('aiModalScore').className = 'badge-pill ok';
        $('aiModalScore').textContent = t('stutter_resolved_badge');
        const stg = $('toolStageContent');
        const cachedRep = state.toolsCache.stutter;
        if (stg && cachedRep && (state.activeTool === 'stutter' || state.activeNav === 'errors')) {
          renderStutterTool(stg, cachedRep);
        }
      } else {
        runBtn.textContent = t('stutter_modal_apply');
        runBtn.disabled = false;
      }
      toast(t('stutter_modal_done', { n: doneCount }), 'ok');

      if (openModeId) {
        dlg.close('');
        openModeConfirmModal(openModeId);
      } else if (navTarget) {
        dlg.close('');
        navigateTo(navTarget[0], navTarget[1]);
      }
    };

    showModalSafe(dlg);
  }

  function renderStutterTool(stage, rep) {
    if (Array.isArray(rep.resolved_incidents)) {
      state.resolvedIncidents = rep.resolved_incidents;
    }
    const allIncidents = rep.incidents || [];
    const activeIncidents = allIncidents.filter((inc) => !isIncidentResolved(inc));
    if (typeof rep._initialActiveCount !== 'number') {
      rep._initialActiveCount = activeIncidents.length;
    }
    const activeCrit = activeIncidents.filter((inc) => inc.severity === 'critical').length;
    const activeWarn = activeIncidents.filter((inc) => inc.severity === 'warn').length;

    let calcScore = 100;
    let crashPen = 0;
    for (const inc of activeIncidents) {
      if (inc.category === 'gpu') calcScore -= 22;
      else if (inc.category === 'power') calcScore -= 25;
      else if (inc.category === 'disk' || inc.category === 'thermal') calcScore -= 18;
      else if (inc.category === 'crash') {
        if (crashPen < 20) {
          const add = Math.min(8, 20 - crashPen);
          crashPen += add;
          calcScore -= add;
        }
      } else if (inc.category === 'network') calcScore -= 6;
      else if (inc.category === 'service') calcScore -= inc.severity === 'warn' ? 5 : 2;
    }
    for (const sig of (rep.live_signals || [])) {
      if (sig.severity === 'critical') calcScore -= 10;
      else if (sig.severity === 'warn') calcScore -= 6;
    }
    const sc = Math.max(15, Math.min(100, calcScore));
    const scCls = sc >= 85 ? 'is-good' : sc >= 65 ? 'is-warn' : 'is-bad';
    let verdictTitle = rep.verdict_title || t('tool_stutter');
    let verdictSub = rep.verdict_subtitle || '';
    if (activeIncidents.length !== rep._initialActiveCount) {
      if (activeIncidents.length === 0) {
        verdictTitle = t('stutter_all_resolved');
        verdictSub = '';
      } else if (activeCrit > 0) {
        verdictTitle = t('stutter_verdict_crit', { n: activeCrit });
        verdictSub = activeIncidents[0]?.title || '';
      } else {
        verdictTitle = t('stutter_verdict_warn', { n: activeIncidents.length });
        verdictSub = activeIncidents[0]?.title || '';
      }
    }

    // Combine currently-resolved incidents + persisted history entries (deduped by canonical key)
    const resolvedMap = new Map();
    for (const r of (state.resolvedIncidents || [])) {
      const rk = canonicalResolvedKey(r);
      if (rk && !resolvedMap.has(rk)) resolvedMap.set(rk, Object.assign({}, r, { key: rk }));
    }
    const resolvedItems = Array.from(resolvedMap.values());
    const tab = state.stutterTab === 'resolved' ? 'resolved' : 'active';

    let listHtml = '';
    if (tab === 'active') {
      listHtml = activeIncidents.length
        ? activeIncidents.map((inc) => {
            const badge = inc.severity === 'critical' ? 'bad' : inc.severity === 'warn' ? 'warn' : 'blue';
            const btnCls = inc.severity === 'critical' ? 'btn-tonal-danger' : 'btn-secondary';
            return `
              <div class="list-row" style="align-items:flex-start;">
                <div class="row-main">
                  <div class="row-title">
                    <span>${esc(inc.title)}</span>
                    <span class="badge-pill ${badge}">${esc(inc.category_label)} ×${inc.count}</span>
                    <span class="muted sm">${esc(inc.last_seen)}</span>
                  </div>
                  <ul class="clean-bullets">
                    <li><strong>${esc(t('stutter_cause'))}:</strong> ${esc(inc.plain_cause)}</li>
                    <li><strong>${esc(t('stutter_fix'))}:</strong> ${esc(inc.fix_hint)}</li>
                  </ul>
                </div>
                <div class="row-actions">
                  <button type="button" class="${btnCls} sm" data-inc-fix="${esc(inc.incident_id)}">${esc(t('stutter_btn_fix'))}</button>
                </div>
              </div>`;
          }).join('')
        : `<div class="empty-ok-state"><i data-ci="shield-check"></i><span>${esc(resolvedItems.length ? t('stutter_all_resolved') : t('stutter_none'))}</span></div>`;
    } else {
      listHtml = resolvedItems.length
        ? resolvedItems.map((r) => `
            <div class="list-row is-resolved" style="align-items:flex-start;">
              <div class="row-main">
                <div class="row-title">
                  <span>${esc(r.title || r.incident_id)}</span>
                  <span class="badge-pill ok">${esc(t('stutter_resolved_badge'))}</span>
                  ${r.category_label ? `<span class="badge-pill">${esc(r.category_label)}</span>` : ''}
                </div>
                <div class="muted sm">${esc(t('stutter_resolved_at', { ts: r.resolved_at || r.last_seen || '' }))}</div>
                ${(r.actions_summary || (r.action_ids && r.action_ids.length)) ? `<div class="row-sub" style="margin-top:4px;">✓ ${esc(localizeResolvedActionSummary(r.actions_summary, r.action_ids))}</div>` : ''}
              </div>
              <div class="row-actions">
                <button type="button" class="btn-ghost sm" data-inc-reopen="${esc(r.key)}">${esc(t('stutter_btn_reopen'))}</button>
              </div>
            </div>`).join('')
        : `<div class="muted sm" style="padding:14px 4px;">${esc(t('stutter_resolved_empty'))}</div>`;
    }

    stage.innerHTML = `
      <div class="stack-md">
        <div class="tool-toolbar">
          <div>
            <h3>${esc(verdictTitle)}</h3>
            <p class="muted sm">${esc(verdictSub)}</p>
          </div>
          <div class="row-inline">
            <div class="seg-group">
              <button type="button" class="seg-btn ${state.stutterHours === 24 ? 'active' : ''}" data-stutter-h="24">${esc(t('stutter_24h'))}</button>
              <button type="button" class="seg-btn ${state.stutterHours === 72 ? 'active' : ''}" data-stutter-h="72">${esc(t('stutter_72h'))}</button>
              <button type="button" class="seg-btn ${state.stutterHours === 168 ? 'active' : ''}" data-stutter-h="168">${esc(t('stutter_7d'))}</button>
            </div>
            <button type="button" class="btn-secondary sm" id="stutterRefreshBtn">${esc(t('btn_refresh'))}</button>
          </div>
        </div>
        <div class="stats-grid">
          <div class="stat-card"><div class="stat-label">${esc(t('stutter_score'))}</div><div class="stat-value ${scCls}">${sc}/100</div></div>
          <div class="stat-card"><div class="stat-label">${esc(t('stutter_critical'))}</div><div class="stat-value">${activeCrit}</div></div>
          <div class="stat-card"><div class="stat-label">${esc(t('stutter_warnings'))}</div><div class="stat-value">${activeWarn}</div></div>
          <div class="stat-card"><div class="stat-label">${esc(t('stutter_events'))}</div><div class="stat-value">${rep.total_events_inspected ?? 0}</div></div>
        </div>
        <div class="row-inline" style="justify-content:space-between;">
          <div class="seg-group" role="tablist">
            <button type="button" class="seg-btn ${tab === 'active' ? 'active' : ''}" data-stutter-tab="active">${esc(t('stutter_tab_active', { n: activeIncidents.length }))}</button>
            <button type="button" class="seg-btn ${tab === 'resolved' ? 'active' : ''}" data-stutter-tab="resolved">${esc(t('stutter_tab_resolved', { n: resolvedItems.length }))}</button>
          </div>
        </div>
        <div class="clean-list">${listHtml}</div>
      </div>`;
    hydrateIcons(stage);
    stage.querySelectorAll('[data-stutter-h]').forEach((b) => {
      b.addEventListener('click', () => {
        state.stutterHours = Number(b.dataset.stutterH) || 168;
        loadToolView('stutter', true);
      });
    });
    stage.querySelectorAll('[data-stutter-tab]').forEach((b) => {
      b.addEventListener('click', () => {
        state.stutterTab = b.dataset.stutterTab === 'resolved' ? 'resolved' : 'active';
        renderStutterTool(stage, rep);
      });
    });
    const rb = $('stutterRefreshBtn');
    if (rb) rb.addEventListener('click', () => loadToolView('stutter', true));
    stage.querySelectorAll('[data-inc-fix]').forEach((b) => {
      b.addEventListener('click', () => {
        const inc = allIncidents.find((x) => x.incident_id === b.dataset.incFix);
        if (inc) openIncidentFixModal(inc);
      });
    });
    stage.querySelectorAll('[data-inc-reopen]').forEach((b) => {
      b.addEventListener('click', async () => {
        const key = b.dataset.incReopen;
        state.resolvedIncidents = (state.resolvedIncidents || []).filter((r) => canonicalResolvedKey(r) !== key);
        if (state.toolsCache.stutter) state.toolsCache.stutter.resolved_incidents = state.resolvedIncidents;
        try {
          const r = await api('/api/tools/stutter/reopen', { method: 'POST', body: { key, incident_id: key } });
          if (Array.isArray(r.resolved_incidents)) {
            state.resolvedIncidents = r.resolved_incidents;
            if (state.toolsCache.stutter) state.toolsCache.stutter.resolved_incidents = r.resolved_incidents;
          }
        } catch (_) {}
        renderStutterTool(stage, rep);
      });
    });
  }

  // ---- Tool 2: Startup Apps (Boot Time Before/After + Locked System Protected + ? Details) ----
  function renderStartupTool(stage, rep) {
    const be = rep.boot_estimate || {};
    const beforeSec = ((be.before_total_ms || 0) / 1000).toFixed(1);
    const afterSec = ((be.after_total_ms || 0) / 1000).toFixed(1);
    const savedSec = ((be.saved_ms || 0) / 1000).toFixed(1);
    const potSec = ((be.potential_extra_ms || 0) / 1000).toFixed(1);
    const maxMs = Math.max(be.before_total_ms || 1, be.after_total_ms || 1, 1);
    const afterPct = Math.round(((be.after_total_ms || 0) / maxMs) * 100);

    const items = rep.items || [];
    const q = state.startupSearch.trim().toLowerCase();
    const filtered = items.filter((it) => {
      if (state.startupFilter === 'startup' && it.kind === 'scheduled_task') return false;
      if (state.startupFilter === 'tasks' && it.kind !== 'scheduled_task') return false;
      if (state.startupFilter === 'high' && it.impact !== 'high') return false;
      if (state.startupFilter === 'disabled' && it.enabled) return false;
      if (state.startupFilter === 'protected' && !it.protected) return false;
      if (q && !`${it.name} ${it.command} ${it.hint}`.toLowerCase().includes(q)) return false;
      return true;
    });

    const filters = [
      ['all', `${t('startup_all')} (${items.length})`],
      ['startup', `${t('startup_apps')} (${rep.startup_count ?? 0})`],
      ['tasks', `${t('startup_tasks')} (${rep.task_count ?? 0})`],
      ['high', `${t('startup_high')} (${rep.high_impact_count ?? 0})`],
      ['disabled', `${t('startup_disabled')} (${rep.disabled_count ?? 0})`],
      ['protected', `${t('startup_protected')} (${items.filter((x) => x.protected).length})`],
    ];

    const rowsHtml = filtered.map((it) => {
      const impCls = it.impact === 'high' ? 'bad' : it.impact === 'medium' ? 'warn' : '';
      const toggleLabel = it.enabled
        ? (it.requires_admin ? t('startup_uac_disable') : t('btn_disable'))
        : (it.requires_admin ? t('startup_uac_enable') : t('btn_enable'));
      return `
        <div class="list-row">
          <div class="row-main">
            <div class="row-title">
              <span>${esc(it.name)}</span>
              <span class="badge-pill ${it.enabled ? 'ok' : ''}">${esc(it.enabled ? t('guard_on') : t('startup_disabled'))}</span>
              <span class="badge-pill">${esc(it.source_label)}</span>
              ${it.impact_label ? `<span class="badge-pill ${impCls}">${esc(it.impact_label)}</span>` : ''}
            </div>
            <div class="row-sub">${esc(it.hint)}</div>
            <div class="startup-cmd-line">${esc(it.command)}</div>
          </div>
          <div class="row-actions">
            <button type="button" class="help-q-btn" title="${esc(t('startup_details_tip'))}" aria-label="${esc(t('startup_details_tip'))}"
              data-exp-name="${esc(it.name)}" data-exp-kind="${esc(it.kind)}" data-exp-cmd="${esc(it.command)}"
              data-exp-prot="${it.protected ? '1' : '0'}" data-exp-hint="${esc(it.hint)}">?</button>
            ${it.protected
              ? `<span class="badge-pill ok">${esc(t('startup_locked'))}</span>`
              : `<button type="button" class="${it.enabled ? 'btn-secondary' : 'btn-tonal'} sm"
                  data-su-id="${esc(it.item_id)}" data-su-next="${it.enabled ? '0' : '1'}">${esc(toggleLabel)}</button>`}
          </div>
        </div>`;
    }).join('');

    stage.innerHTML = `
      <div class="stack-md">
        <div class="boot-compare-card">
          <div class="section-head compact" style="margin-bottom:0;">
            <strong>${esc(t('startup_boot_title'))}</strong>
            <span class="badge-pill ${be.saved_ms > 0 ? 'ok' : (be.potential_extra_ms > 0 ? 'warn' : 'blue')}">${be.saved_ms > 0 ? esc(t('startup_saved', { sec: savedSec, pct: be.saved_pct || 0 })) : esc(t('startup_potential', { sec: potSec }))}</span>
          </div>
          <div class="boot-bars-grid">
            <div class="boot-bar-box">
              <div class="muted sm">${esc(t('startup_before'))}</div>
              <strong>${beforeSec} s</strong>
              <div class="progress-track"><div class="progress-fill bad" style="width:100%"></div></div>
            </div>
            <div class="boot-bar-box">
              <div class="muted sm">${esc(t('startup_after'))}</div>
              <strong>${afterSec} s</strong>
              <div class="progress-track"><div class="progress-fill ${be.saved_ms > 0 ? 'good' : (be.potential_extra_ms > 0 ? 'warn' : '')}" style="width:${afterPct}%"></div></div>
            </div>
          </div>
        </div>

        <div class="tool-toolbar">
          <div class="filter-pills">
            ${filters.map(([k, lbl]) => `<button type="button" class="filter-pill ${state.startupFilter === k ? 'active' : ''}" data-su-filter="${k}">${esc(lbl)}</button>`).join('')}
          </div>
          <div class="row-inline">
            <input type="search" class="startup-search-input" id="startupSearchInput" value="${esc(state.startupSearch)}" placeholder="${esc(t('startup_search_ph'))}">
            <button type="button" class="btn-secondary sm" id="startupRefreshBtn">${esc(t('btn_refresh'))}</button>
          </div>
        </div>

        <div class="clean-list">${rowsHtml}</div>
      </div>`;

    stage.querySelectorAll('[data-su-filter]').forEach((b) => {
      b.addEventListener('click', () => {
        state.startupFilter = b.dataset.suFilter;
        renderStartupTool(stage, rep);
      });
    });
    const sInp = $('startupSearchInput');
    if (sInp) {
      sInp.addEventListener('input', () => {
        state.startupSearch = sInp.value;
        renderStartupTool(stage, rep);
        const again = $('startupSearchInput');
        if (again) { again.focus(); again.setSelectionRange(again.value.length, again.value.length); }
      });
    }
    const rBtn = $('startupRefreshBtn');
    if (rBtn) rBtn.addEventListener('click', () => loadToolView('startup', true));

    stage.querySelectorAll('[data-exp-name]').forEach((b) => {
      b.addEventListener('click', () => openExplainModal({
        topic: 'startup',
        name: b.dataset.expName,
        kind: b.dataset.expKind,
        command: b.dataset.expCmd,
        protected: b.dataset.expProt === '1',
        hint: b.dataset.expHint,
      }));
    });
    stage.querySelectorAll('[data-su-id]').forEach((b) => {
      b.addEventListener('click', async () => {
        b.disabled = true;
        try {
          const res = await api('/api/tools/startup/toggle', {
            method: 'POST',
            body: { item_id: b.dataset.suId, enable: b.dataset.suNext === '1' },
          });
          if (res.report) state.toolsCache.startup = res.report;
          if (res.backups) state.backups = res.backups;
          renderStartupTool(stage, state.toolsCache.startup || rep);
          renderBackups();
          toast(res.message || t('btn_apply'), res.ok ? 'ok' : 'warn');
        } catch (_) { toast(t('err_request'), 'bad'); }
      });
    });
  }

  // ---- Tool 2b: App Uninstaller (Geek Uninstaller-style compact table with native icons & right-click menu) ----
  const FALLBACK_APP_SVG = '<svg class="geek-app-ico-fallback" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.35" aria-hidden="true"><rect x="2" y="2.5" width="12" height="11" rx="2" fill="currentColor" fill-opacity="0.14"/><path d="M2 5.5h12"/></svg>';

  function formatUninstSizeKb(kb) {
    if (!kb || kb <= 0) return '';
    const dec = ['tr', 'fr', 'ru', 'es', 'de', 'pt', 'it'].includes(state.lang) ? ',' : '.';
    const fmt = (val, digits) => val.toFixed(digits).replace('.', dec);
    if (kb >= 1024 * 1024) {
      const gb = kb / (1024 * 1024);
      return `${fmt(gb, gb >= 100 ? 0 : gb >= 10 ? 1 : 2)} GB`;
    }
    if (kb >= 1024) {
      const mb = kb / 1024;
      return `${fmt(mb, mb >= 100 ? 0 : mb >= 10 ? 1 : 2)} MB`;
    }
    return `${Math.round(kb)} KB`;
  }

  function formatUninstDate(isoDate) {
    if (!isoDate || isoDate.length < 10) return '';
    const [y, m, d] = isoDate.slice(0, 10).split('-').map(Number);
    if (!y || !m || !d) return isoDate;
    const monthsEn = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
    const monthsTr = ['Oca', 'Şub', 'Mar', 'Nis', 'May', 'Haz', 'Tem', 'Ağu', 'Eyl', 'Eki', 'Kas', 'Ara'];
    const monthsFr = ['janv.', 'févr.', 'mars', 'avr.', 'mai', 'juin', 'juil.', 'août', 'sept.', 'oct.', 'nov.', 'déc.'];
    const monthsRu = ['янв', 'фев', 'мар', 'апр', 'май', 'июн', 'июл', 'авг', 'сен', 'окт', 'ноя', 'дек'];
    const monthsEs = ['ene', 'feb', 'mar', 'abr', 'may', 'jun', 'jul', 'ago', 'sep', 'oct', 'nov', 'dic'];
    const monthsDe = ['Jan.', 'Feb.', 'März', 'Apr.', 'Mai', 'Juni', 'Juli', 'Aug.', 'Sep.', 'Okt.', 'Nov.', 'Dez.'];
    const monthsPt = ['jan', 'fev', 'mar', 'abr', 'mai', 'jun', 'jul', 'ago', 'set', 'out', 'nov', 'dez'];
    const monthsIt = ['gen', 'feb', 'mar', 'apr', 'mag', 'giu', 'lug', 'ago', 'set', 'ott', 'nov', 'dic'];
    const dd = String(d).padStart(2, '0');
    if (state.lang === 'tr') return `${dd} ${monthsTr[m - 1] || m} ${y}`;
    if (state.lang === 'fr') return `${dd} ${monthsFr[m - 1] || m} ${y}`;
    if (state.lang === 'ru') return `${dd} ${monthsRu[m - 1] || m} ${y}`;
    if (state.lang === 'es') return `${dd} ${monthsEs[m - 1] || m} ${y}`;
    if (state.lang === 'de') return `${dd}. ${monthsDe[m - 1] || m} ${y}`;
    if (state.lang === 'pt') return `${dd} ${monthsPt[m - 1] || m} ${y}`;
    if (state.lang === 'it') return `${dd} ${monthsIt[m - 1] || m} ${y}`;
    if (state.lang === 'zh' || state.lang === 'ja') return `${y}年${m}月${d}日`;
    if (state.lang === 'ko') return `${y}년 ${m}월 ${d}일`;
    return `${monthsEn[m - 1] || m} ${dd}, ${y}`;
  }

  function closeGeekContextMenu() {
    const old = document.getElementById('geekCtxMenu');
    if (old) old.remove();
  }

  function showFileContextMenu(x, y, opts) {
    closeGeekContextMenu();
    if (!opts || !opts.path) return;
    const menu = document.createElement('div');
    menu.id = 'geekCtxMenu';
    menu.className = 'geek-ctx-menu';
    menu.innerHTML = `
      <button type="button" class="geek-ctx-item primary" data-act="open">${esc(t('ctx_show_location'))}</button>
      <button type="button" class="geek-ctx-item" data-act="copy">${esc(t('ctx_copy_path'))}</button>
      ${opts.canRecycle ? `<div class="geek-ctx-sep"></div><button type="button" class="geek-ctx-item danger" data-act="recycle">${esc(t('ctx_recycle_one'))}</button>` : ''}
    `;
    document.body.appendChild(menu);
    const mw = menu.offsetWidth || 210;
    const mh = menu.offsetHeight || 110;
    const left = Math.min(x, window.innerWidth - mw - 10);
    const top = Math.min(y, window.innerHeight - mh - 10);
    menu.style.left = `${Math.max(8, left)}px`;
    menu.style.top = `${Math.max(8, top)}px`;

    menu.querySelectorAll('.geek-ctx-item').forEach((btn) => {
      btn.addEventListener('click', async () => {
        const act = btn.dataset.act;
        closeGeekContextMenu();
        if (act === 'open') {
          await openPathInExplorer(opts.path);
        } else if (act === 'copy') {
          try { await navigator.clipboard.writeText(opts.path); toast(t('ctx_path_copied'), 'ok'); } catch (_) {}
        } else if (act === 'recycle' && typeof opts.onRecycle === 'function') {
          await opts.onRecycle();
        }
      });
    });
  }

  function triggerAppUninstall(app) {
    if (!app) return;
    closeGeekContextMenu();
    state.localScanActive = true;
    updateGlobalScanBar(true, 45, t('uninst_launching', { name: app.name }), '');
    toast(t('uninst_launching', { name: app.name }), 'ok');
    api('/api/tools/uninstaller/uninstall', {
      method: 'POST',
      body: { app_id: app.id },
    }).then((res) => {
      state.localScanActive = false;
      updateGlobalScanBar(false);
      openUninstallerLeftoverModal(app, res.leftovers, 'post_uninstall', res.message);
      delete state.toolsCache.uninstaller;
      loadToolView('uninstaller', true);
    }).catch(() => {
      state.localScanActive = false;
      updateGlobalScanBar(false);
      toast(t('err_request'), 'bad');
    });
  }

  function triggerAppForceOrScan(app, mode) {
    if (!app) return;
    closeGeekContextMenu();
    if (mode === 'force_remove' && app.protected) {
      toast(app.protected_reason || t('uninst_protected_badge'), 'warn');
      return;
    }
    state.localScanActive = true;
    updateGlobalScanBar(true, 55, t('uninst_scanning_force', { name: app.name }), app.install_location || '');
    api('/api/tools/uninstaller/leftovers', {
      method: 'POST',
      body: {
        app_id: app.id,
        mode,
        app_name: app.name,
        publisher: app.publisher,
        install_location: app.install_location,
        source: app.source,
      },
    }).then((repLo) => {
      state.localScanActive = false;
      updateGlobalScanBar(false);
      openUninstallerLeftoverModal(app, repLo, mode, repLo.message);
    }).catch(() => {
      state.localScanActive = false;
      updateGlobalScanBar(false);
      toast(t('err_request'), 'bad');
    });
  }

  function showGeekContextMenu(x, y, app) {
    closeGeekContextMenu();
    if (!app) return;
    const menu = document.createElement('div');
    menu.id = 'geekCtxMenu';
    menu.className = 'geek-ctx-menu';
    const regFull = app.reg_hive && app.reg_key_path ? `${app.reg_hive}\\${app.reg_key_path}` : '';
    menu.innerHTML = `
      <button type="button" class="geek-ctx-item primary" data-act="uninstall">${esc(t('uninst_btn_uninstall'))}</button>
      <button type="button" class="geek-ctx-item danger" data-act="force" ${app.protected ? `disabled title="${esc(app.protected_reason)}"` : ''}>${esc(t('uninst_btn_force'))}</button>
      <button type="button" class="geek-ctx-item" data-act="scan">${esc(t('uninst_btn_scan_lo'))}</button>
      <div class="geek-ctx-sep"></div>
      <button type="button" class="geek-ctx-item" data-act="folder" ${!app.install_location ? 'disabled' : ''}>${esc(t('uninst_btn_folder'))}</button>
      <button type="button" class="geek-ctx-item" data-act="copyreg" ${!regFull ? 'disabled' : ''}>${esc(t('uninst_btn_copy_reg'))}</button>
    `;
    document.body.appendChild(menu);
    const mw = menu.offsetWidth || 195;
    const mh = menu.offsetHeight || 175;
    const left = Math.min(x, window.innerWidth - mw - 10);
    const top = Math.min(y, window.innerHeight - mh - 10);
    menu.style.left = `${Math.max(8, left)}px`;
    menu.style.top = `${Math.max(8, top)}px`;

    menu.querySelectorAll('.geek-ctx-item').forEach((btn) => {
      btn.addEventListener('click', async () => {
        const act = btn.dataset.act;
        closeGeekContextMenu();
        if (act === 'uninstall') triggerAppUninstall(app);
        else if (act === 'force') triggerAppForceOrScan(app, 'force_remove');
        else if (act === 'scan') triggerAppForceOrScan(app, 'post_uninstall');
        else if (act === 'folder' && app.install_location) {
          try { await api('/api/tools/open-path', { method: 'POST', body: { path: app.install_location } }); } catch (_) {}
        } else if (act === 'copyreg' && regFull) {
          try { await navigator.clipboard.writeText(regFull); toast(t('uninst_reg_copied'), 'ok'); } catch (_) {}
        }
      });
    });
  }

  function renderUninstallerTool(stage, rep) {
    closeGeekContextMenu();
    const apps = rep.apps || [];
    const appMap = new Map(apps.map((a) => [a.id, a]));

    stage.innerHTML = `
      <div class="geek-shell">
        <div class="geek-topbar">
          <div class="seg-group geek-seg" role="group">
            <button type="button" class="seg-btn ${state.uninstSource === 'desktop' ? 'active' : ''}" data-uninst-src="desktop">${esc(t('uninst_desktop'))}</button>
            <button type="button" class="seg-btn ${state.uninstSource === 'store' ? 'active' : ''}" data-uninst-src="store">${esc(t('uninst_store'))}</button>
          </div>
          <div class="geek-actions-bar">
            <button type="button" class="btn-secondary xs" id="geekActUninstall" disabled>${esc(t('uninst_btn_uninstall'))}</button>
            <button type="button" class="btn-tonal-danger xs" id="geekActForce" disabled>${esc(t('uninst_btn_force'))}</button>
            <button type="button" class="btn-ghost xs" id="geekActFolder" disabled>${esc(t('uninst_btn_folder'))}</button>
            <button type="button" class="btn-ghost xs" id="uninstRefreshBtn">${esc(t('btn_refresh'))}</button>
          </div>
        </div>

        <div class="geek-table-wrap">
          <div class="geek-thead">
            <button type="button" class="geek-th left" data-sort="name" id="geekThName">${esc(t('uninst_col_name'))} <span class="geek-sort-ind"></span></button>
            <button type="button" class="geek-th right" data-sort="size" id="geekThSize">${esc(t('uninst_col_size'))} <span class="geek-sort-ind"></span></button>
            <button type="button" class="geek-th right" data-sort="date" id="geekThDate">${esc(t('uninst_col_date'))} <span class="geek-sort-ind"></span></button>
          </div>
          <div class="geek-tbody" id="geekTbody" role="listbox"></div>
        </div>

        <div class="geek-search-wrap">
          <input type="search" class="geek-search-input" id="uninstSearchInp" value="${esc(state.uninstSearch)}" placeholder="${esc(t('uninst_search_ph'))}" autocomplete="off">
        </div>

        <div class="geek-statusbar">
          <span id="geekStatusTotal"></span>
          <span class="muted" id="geekStatusHint">${esc(t('uninst_footer_hint'))}</span>
        </div>
      </div>`;

    const syncActionButtons = () => {
      const sel = appMap.get(state.uninstSelectedId) || null;
      const bUn = $('geekActUninstall');
      const bFo = $('geekActForce');
      const bFl = $('geekActFolder');
      if (bUn) bUn.disabled = !sel;
      if (bFo) {
        bFo.disabled = !sel || Boolean(sel.protected);
        bFo.title = sel && sel.protected ? sel.protected_reason : '';
      }
      if (bFl) bFl.disabled = !sel || !sel.install_location;
    };

    const renderRows = () => {
      const q = state.uninstSearch.trim().toLowerCase();
      let list = apps.filter((a) => {
        if (!q) return true;
        return `${a.name} ${a.publisher} ${a.version}`.toLowerCase().includes(q);
      });

      const dir = state.uninstSortDir === 'desc' ? -1 : 1;
      list = [...list].sort((a, b) => {
        if (state.uninstSort === 'size') {
          return (((a.size_kb || 0) - (b.size_kb || 0)) * dir) || a.name.localeCompare(b.name);
        }
        if (state.uninstSort === 'date') {
          return ((a.install_date || '').localeCompare(b.install_date || '') * dir) || a.name.localeCompare(b.name);
        }
        return a.name.localeCompare(b.name) * dir;
      });

      if (!list.some((a) => a.id === state.uninstSelectedId)) {
        state.uninstSelectedId = list.length ? list[0].id : '';
      }

      // Update sort chevrons in header
      stage.querySelectorAll('.geek-th').forEach((th) => {
        const ind = th.querySelector('.geek-sort-ind');
        if (!ind) return;
        if (th.dataset.sort === state.uninstSort) {
          ind.textContent = state.uninstSortDir === 'asc' ? '▾' : '▴';
          th.classList.add('sorted');
        } else {
          ind.textContent = '';
          th.classList.remove('sorted');
        }
      });

      const tbody = $('geekTbody');
      if (!tbody) return;
      if (!list.length) {
        tbody.innerHTML = `<div class="geek-empty">${esc(t('uninst_empty'))}</div>`;
      } else {
        tbody.innerHTML = list.map((a) => {
          const isSel = a.id === state.uninstSelectedId;
          const archTag = a.arch === '32-bit' ? ' (32-bit)' : '';
          const iconUrl = `/api/tools/uninstaller/icon?id=${encodeURIComponent(a.id)}&token=${encodeURIComponent(TOKEN)}`;
          const sizeTxt = formatUninstSizeKb(a.size_kb);
          const dateTxt = formatUninstDate(a.install_date);
          const tip = [a.name, a.version ? `v${a.version}` : '', a.publisher !== '—' ? a.publisher : '', a.install_location || ''].filter(Boolean).join(' • ');
          return `
            <div class="geek-row ${isSel ? 'selected' : ''}" data-app-id="${esc(a.id)}" role="option" aria-selected="${isSel ? 'true' : 'false'}" title="${esc(tip)}">
              <div class="geek-cell-name">
                <span class="geek-ico-slot">${FALLBACK_APP_SVG}<img class="geek-app-ico" src="${iconUrl}" width="16" height="16" loading="lazy" alt="" onload="this.classList.add('loaded')" onerror="this.remove()"></span>
                <span class="geek-app-title">${esc(a.name)}</span>${archTag ? `<span class="geek-arch-tag">${esc(archTag)}</span>` : ''}${a.protected ? `<span class="geek-lock-tag" title="${esc(a.protected_reason)}">• ${esc(t('uninst_protected_badge'))}</span>` : ''}
              </div>
              <div class="geek-cell-size">${esc(sizeTxt)}</div>
              <div class="geek-cell-date">${esc(dateTxt)}</div>
            </div>`;
        }).join('');

        tbody.querySelectorAll('.geek-row').forEach((row) => {
          const id = row.dataset.appId;
          row.addEventListener('click', () => {
            closeGeekContextMenu();
            state.uninstSelectedId = id;
            tbody.querySelectorAll('.geek-row.selected').forEach((r) => {
              r.classList.remove('selected');
              r.setAttribute('aria-selected', 'false');
            });
            row.classList.add('selected');
            row.setAttribute('aria-selected', 'true');
            syncActionButtons();
          });
          row.addEventListener('dblclick', () => {
            const app = appMap.get(id);
            if (app) triggerAppUninstall(app);
          });
          row.addEventListener('contextmenu', (ev) => {
            ev.preventDefault();
            state.uninstSelectedId = id;
            tbody.querySelectorAll('.geek-row.selected').forEach((r) => r.classList.remove('selected'));
            row.classList.add('selected');
            syncActionButtons();
            showGeekContextMenu(ev.clientX, ev.clientY, appMap.get(id));
          });
        });
      }

      const totalKb = list.reduce((acc, a) => acc + (a.size_kb || 0), 0);
      const totalStr = formatUninstSizeKb(totalKb) || '0 MB';
      const statusEl = $('geekStatusTotal');
      if (statusEl) {
        statusEl.textContent = t('uninst_footer_total', { n: list.length, size: totalStr });
      }
      syncActionButtons();
    };

    // Wire header sort buttons
    stage.querySelectorAll('.geek-th').forEach((th) => {
      th.addEventListener('click', () => {
        const col = th.dataset.sort;
        if (state.uninstSort === col) {
          state.uninstSortDir = state.uninstSortDir === 'asc' ? 'desc' : 'asc';
        } else {
          state.uninstSort = col;
          state.uninstSortDir = col === 'name' ? 'asc' : 'desc';
        }
        renderRows();
      });
    });

    // Source tabs
    stage.querySelectorAll('[data-uninst-src]').forEach((btn) => {
      btn.addEventListener('click', () => {
        const src = btn.dataset.uninstSrc;
        if (src && src !== state.uninstSource) {
          state.uninstSource = src;
          state.uninstSelectedId = '';
          delete state.toolsCache.uninstaller;
          loadToolView('uninstaller', true);
        }
      });
    });

    // Top action buttons
    if ($('geekActUninstall')) {
      $('geekActUninstall').addEventListener('click', () => triggerAppUninstall(appMap.get(state.uninstSelectedId)));
    }
    if ($('geekActForce')) {
      $('geekActForce').addEventListener('click', () => triggerAppForceOrScan(appMap.get(state.uninstSelectedId), 'force_remove'));
    }
    if ($('geekActFolder')) {
      $('geekActFolder').addEventListener('click', async () => {
        const sel = appMap.get(state.uninstSelectedId);
        if (sel && sel.install_location) {
          try { await api('/api/tools/open-path', { method: 'POST', body: { path: sel.install_location } }); } catch (_) {}
        }
      });
    }
    if ($('uninstRefreshBtn')) {
      $('uninstRefreshBtn').addEventListener('click', () => {
        delete state.toolsCache.uninstaller;
        loadToolView('uninstaller', true);
      });
    }

    // Live filter input (only re-renders rows, never loses focus!)
    const searchInp = $('uninstSearchInp');
    if (searchInp) {
      searchInp.addEventListener('input', () => {
        state.uninstSearch = searchInp.value;
        renderRows();
      });
    }

    renderRows();
  }

  function renderUninstallerModalList() {
    const ctx = state.uninstModalCtx;
    if (!ctx) return;
    const lo = ctx.leftovers || { items: [] };
    const items = lo.items || [];
    const listEl = $('uninstLeftoverList');
    const selectBar = $('uninstSelectBar');
    const purgeBtn = $('uninstPurgeBtn');
    const killBar = $('uninstKillProcBar');
    const killTxt = $('uninstKillProcText');
    const badge = $('uninstModalBadge');

    if (badge) {
      badge.textContent = items.length > 0 ? `${items.length} • ${lo.total_human || '—'}` : '0';
      badge.className = `badge-pill ${items.length > 0 ? 'bad' : 'ok'}`;
    }
    if (killBar && killTxt) {
      const procs = lo.running_processes || [];
      if (procs.length > 0) {
        killTxt.textContent = t('uninst_kill_procs', { procs: procs.join(', ') });
        killBar.classList.remove('hidden');
      } else {
        killBar.classList.add('hidden');
      }
    }

    if (!items.length) {
      if (selectBar) selectBar.classList.add('hidden');
      if (purgeBtn) purgeBtn.classList.add('hidden');
      if (listEl) {
        listEl.innerHTML = `<div class="notice-bar ok">${esc(t('uninst_no_leftovers'))}</div>`;
      }
      return;
    }

    if (selectBar) selectBar.classList.remove('hidden');
    if (purgeBtn) {
      purgeBtn.classList.remove('hidden');
      purgeBtn.disabled = false;
      purgeBtn.textContent = t('uninst_purge_btn');
    }

    if (listEl) {
      listEl.innerHTML = items.map((it, idx) => {
        const isReg = it.kind === 'registry';
        const kindLabel = isReg
          ? t('uninst_kind_reg')
          : it.kind === 'folder'
            ? t('uninst_kind_folder')
            : t('uninst_kind_file');
        const kindCls = isReg ? 'warn' : 'blue';
        return `
          <label class="list-row uninst-lo-row">
            <input type="checkbox" class="std-check uninst-lo-chk" data-idx="${idx}" ${it.selected !== false ? 'checked' : ''}>
            <div class="row-main">
              <div class="row-title">
                <span class="badge-pill ${kindCls}">${esc(kindLabel)}</span>
                <span class="badge-pill">${esc(it.label)}</span>
                ${!isReg && it.size_human && it.size_human !== '—' ? `<span class="badge-pill">${esc(it.size_human)}</span>` : ''}
              </div>
              <div class="startup-cmd-line">${esc(it.path)}</div>
            </div>
          </label>`;
      }).join('');

      const syncSummary = () => {
        const chks = [...listEl.querySelectorAll('.uninst-lo-chk')];
        let fsN = 0;
        let regN = 0;
        chks.forEach((c) => {
          const it = items[Number(c.dataset.idx)];
          if (!it) return;
          it.selected = c.checked;
          if (c.checked) {
            if (it.kind === 'registry') regN += 1;
            else fsN += 1;
          }
        });
        const totalSel = fsN + regN;
        const master = $('uninstSelectAllChk');
        if (master) {
          master.checked = totalSel === items.length && items.length > 0;
          master.indeterminate = totalSel > 0 && totalSel < items.length;
        }
        const sumEl = $('uninstSelSummary');
        if (sumEl) sumEl.textContent = t('uninst_sel_summary', { n: totalSel, fs: fsN, reg: regN });
        if (purgeBtn) purgeBtn.disabled = totalSel === 0;
      };

      listEl.querySelectorAll('.uninst-lo-chk').forEach((c) => c.addEventListener('change', syncSummary));
      const master = $('uninstSelectAllChk');
      if (master) {
        master.onchange = () => {
          listEl.querySelectorAll('.uninst-lo-chk').forEach((c) => { c.checked = master.checked; });
          syncSummary();
        };
      }
      syncSummary();
    }
  }

  function openUninstallerLeftoverModal(app, leftovers, mode, customSub) {
    const dlg = $('uninstallerModal');
    if (!dlg) return;
    state.uninstModalCtx = { app, leftovers: leftovers || { items: [] }, mode };
    $('uninstModalTitle').textContent = mode === 'force_remove'
      ? t('uninst_modal_force', { name: app.name })
      : t('uninst_modal_post', { name: app.name });
    $('uninstModalSub').textContent = customSub || (leftovers && leftovers.message) || '';
    $('uninstPermNotice').textContent = t('uninst_perm_notice');
    renderUninstallerModalList();
    if (!dlg.open) dlg.showModal();
  }

  async function rescanCurrentUninstallerModal() {
    const ctx = state.uninstModalCtx;
    if (!ctx) return;
    const btn = $('uninstRescanBtn');
    if (btn) btn.disabled = true;
    state.localScanActive = true;
    updateGlobalScanBar(true, 60, t('uninst_rescan'), '');
    try {
      const repLo = await api('/api/tools/uninstaller/leftovers', {
        method: 'POST',
        body: {
          app_id: ctx.app.id,
          mode: ctx.mode,
          app_name: ctx.app.name,
          publisher: ctx.app.publisher,
          install_location: ctx.app.install_location,
          source: ctx.app.source,
        },
      });
      ctx.leftovers = repLo;
      $('uninstModalSub').textContent = repLo.message || '';
      renderUninstallerModalList();
    } catch (_) {
      toast(t('err_request'), 'bad');
    } finally {
      state.localScanActive = false;
      updateGlobalScanBar(false);
      if (btn) btn.disabled = false;
    }
  }

  async function executeUninstallerPurge() {
    const ctx = state.uninstModalCtx;
    if (!ctx) return;
    const items = (ctx.leftovers && ctx.leftovers.items) || [];
    const selected = items.filter((it) => it.selected !== false);
    if (!selected.length) {
      toast(t('uninst_none_selected'), 'warn');
      return;
    }
    const fsPaths = selected.filter((it) => it.kind !== 'registry').map((it) => it.path);
    const regPaths = selected.filter((it) => it.kind === 'registry').map((it) => it.path);
    const killChk = $('uninstKillProcChk');
    const killDir = (killChk && killChk.checked && ctx.leftovers && ctx.leftovers.install_location)
      ? ctx.leftovers.install_location
      : '';

    const btn = $('uninstPurgeBtn');
    if (btn) {
      btn.disabled = true;
      btn.textContent = t('uninst_purging');
    }
    state.localScanActive = true;
    updateGlobalScanBar(true, 70, t('uninst_purging'), '');
    try {
      const res = await api('/api/tools/uninstaller/purge', {
        method: 'POST',
        body: {
          fs_paths: fsPaths,
          reg_paths: regPaths,
          kill_install_dir: killDir,
        },
      });
      toast(res.message || t('uninst_purge_btn'), res.ok && res.failed_count === 0 ? 'ok' : 'warn');
      delete state.toolsCache.uninstaller;
      await rescanCurrentUninstallerModal();
      if (state.activeTool === 'uninstaller') {
        loadToolView('uninstaller', true);
      }
      if (res.failed_count === 0 && (!ctx.leftovers || !ctx.leftovers.items || ctx.leftovers.items.length === 0)) {
        const dlg = $('uninstallerModal');
        if (dlg && dlg.open) dlg.close('');
      }
    } catch (_) {
      toast(t('err_request'), 'bad');
      if (btn) {
        btn.disabled = false;
        btn.textContent = t('uninst_purge_btn');
      }
    } finally {
      state.localScanActive = false;
      updateGlobalScanBar(false);
    }
  }

  // ---- Tool 3: Hardware Specs (3D Liquid Glass Component Cards with Dedicated Icons) ----
  function parseSpecMeta(kind, rawVal) {
    const val = String(rawVal || '—').trim();
    if (!val || val === '—') return { main: '—', chips: [] };
    if (kind === 'cpu') {
      const m = val.match(/^(.+?)\s*\(([^)]+)\)\s*$/);
      const vendor = /amd|ryzen/i.test(val) ? 'AMD' : /intel|core/i.test(val) ? 'Intel' : '';
      if (m) {
        return { main: m[1].trim(), chips: [vendor, m[2].trim()].filter(Boolean) };
      }
      return { main: val, chips: vendor ? [vendor] : [] };
    }
    if (kind === 'ram') {
      const parts = val.split('•').map((s) => s.trim()).filter(Boolean);
      if (parts.length >= 2) return { main: parts[0], chips: parts.slice(1) };
      return { main: val, chips: [] };
    }
    if (kind === 'gpu') {
      const vendor = /nvidia|geforce|rtx|gtx/i.test(val) ? 'NVIDIA' : /amd|radeon/i.test(val) ? 'AMD' : /intel|arc/i.test(val) ? 'Intel' : '';
      return { main: val, chips: vendor ? [vendor] : [] };
    }
    if (kind === 'mobo') {
      const vendorMatch = val.match(/^(ASUSTeK COMPUTER INC\.|Micro-Star International Co\., Ltd\.|Gigabyte Technology Co\., Ltd\.|ASRock|MSI|ASUS|Gigabyte|Lenovo|HP|Dell Inc\.)\s+(.+)$/i);
      if (vendorMatch) {
        const cleanVendor = vendorMatch[1].replace(/COMPUTER INC\.|Co\., Ltd\.|Technology|Inc\./gi, '').trim();
        return { main: vendorMatch[2].trim(), chips: [cleanVendor] };
      }
      return { main: val, chips: [] };
    }
    if (kind === 'bios') {
      const m = val.match(/^(.+?)\s*\(([^)]+)\)\s*$/);
      if (m) return { main: `v${m[1].trim()}`, chips: [m[2].trim()] };
      return { main: val, chips: [] };
    }
    if (kind === 'os') {
      const m = val.match(/^(.+?)\s*\(([^)]+)\)\s*$/);
      if (m) return { main: m[1].trim(), chips: [m[2].trim()] };
      return { main: val, chips: [] };
    }
    return { main: val, chips: [] };
  }

  function renderSpecsTool(stage) {
    const sp = state.specs || {};
    const cards = [
      { kind: 'cpu', ico: 'cpu', tag: 'CPU', label: t('specs_cpu'), raw: sp.cpu_name, tone: 'emerald' },
      { kind: 'ram', ico: 'ram', tag: 'RAM', label: t('specs_ram'), raw: sp.ram_total, tone: 'cyan' },
      { kind: 'gpu', ico: 'gpu', tag: 'GPU', label: t('specs_gpu'), raw: sp.gpu_name, tone: 'teal' },
      { kind: 'mobo', ico: 'motherboard', tag: 'BOARD', label: t('specs_mobo'), raw: sp.motherboard, tone: 'indigo' },
      { kind: 'bios', ico: 'bios', tag: 'BIOS', label: t('specs_bios'), raw: sp.bios_version, tone: 'amber' },
      { kind: 'os', ico: 'os', tag: 'OS', label: t('specs_os'), raw: sp.os_version, tone: 'sky' },
    ];

    const cardsHtml = cards.map((c) => {
      const parsed = parseSpecMeta(c.kind, c.raw);
      const chipsHtml = parsed.chips.length
        ? `<div class="hw-chips">${parsed.chips.map((ch) => `<span class="hw-chip">${esc(ch)}</span>`).join('')}</div>`
        : '';
      return `
        <article class="hw-glass-card tone-${c.tone}">
          <div class="hw-card-top">
            <span class="hw-ico-badge"><i data-ci="${c.ico}"></i></span>
            <span class="hw-tag-pill">${esc(c.tag)}</span>
          </div>
          <div class="hw-card-body">
            <span class="hw-label">${esc(c.label)}</span>
            <strong class="hw-value" title="${esc(c.raw || '—')}">${esc(parsed.main)}</strong>
            ${chipsHtml}
          </div>
        </article>`;
    }).join('');

    stage.innerHTML = `
      <div class="stack-md">
        <div class="section-head compact">
          <div>
            <h2>${esc(t('tool_specs'))}</h2>
            <p class="muted sm">${esc(t('specs_sub'))}</p>
          </div>
          <button type="button" class="btn-secondary sm" id="copySpecsBtn"><i data-ci="copy"></i> <span>${esc(t('specs_copy_btn'))}</span></button>
        </div>
        <div class="specs-grid hw-showcase-grid">${cardsHtml}</div>
      </div>`;
    hydrateIcons(stage);

    const copyBtn = $('copySpecsBtn');
    if (copyBtn) {
      copyBtn.addEventListener('click', async () => {
        const text = cards.map((c) => `${c.label}: ${c.raw || '—'}`).join('\n');
        try {
          await navigator.clipboard.writeText(text);
          toast(t('specs_copied'), 'ok');
        } catch (_) {
          toast(t('err_request'), 'warn');
        }
      });
    }
  }

  // ---- Tool 4: Temperatures ----
  function renderThermalTool(stage, data) {
    const sn = data.snapshot || {};
    const prof = data.profile || 'Otomatik';
    stage.innerHTML = `
      <div class="stack-md">
        <div class="tool-toolbar">
          <h3>${esc(t('tool_thermal'))}</h3>
          <button type="button" class="btn-secondary sm" id="thermalRefreshBtn">${esc(t('btn_refresh'))}</button>
        </div>
        <div class="thermal-grid">
          <div class="thermal-card">
            <div class="row-title"><span>${esc(t('thermal_cpu'))}</span><span class="badge-pill ${sn.cpu_is_live ? 'ok' : ''}">${esc(sn.cpu_is_live ? t('thermal_live') : t('thermal_est'))}</span></div>
            <div class="stat-value">${sn.cpu_is_live ? '' : '~'}${Math.round(sn.cpu_temp_c || 0)} °C</div>
            <div class="muted sm">${esc(sn.cpu_source || '')}</div>
          </div>
          <div class="thermal-card">
            <div class="row-title"><span>${esc(t('thermal_gpu'))}</span><span class="badge-pill ${sn.gpu_is_live ? 'ok' : ''}">${esc(sn.gpu_is_live ? t('thermal_live') : '—')}</span></div>
            <div class="stat-value">${sn.gpu_temp_c != null ? `${Math.round(sn.gpu_temp_c)} °C` : '—'}</div>
            <div class="muted sm">${esc(sn.gpu_name || '')}${sn.gpu_power_w != null ? ` • ${Math.round(sn.gpu_power_w)} W` : ''}</div>
          </div>
          <div class="thermal-card">
            <div class="row-title"><span>${esc(t('thermal_mobo'))}</span><span class="badge-pill ${sn.mobo_is_live ? 'ok' : ''}">${esc(sn.mobo_is_live ? t('thermal_live') : t('thermal_est'))}</span></div>
            <div class="stat-value">${sn.mobo_is_live ? '' : '~'}${Math.round(sn.mobo_temp_c || 0)} °C</div>
            <div class="muted sm">${esc(sn.mobo_source || '')}</div>
          </div>
        </div>
        <div class="list-row">
          <div class="row-main">
            <div class="row-title"><span>${esc(t('thermal_cooling_title'))}</span></div>
            <div class="row-sub">${esc(t('thermal_cooling_sub'))}</div>
          </div>
          <div class="row-actions">
            <button type="button" class="${prof !== 'Sessiz' ? 'btn-tonal' : 'btn-secondary'} sm" data-cool-prof="Otomatik">${esc(t('thermal_active'))}</button>
            <button type="button" class="${prof === 'Sessiz' ? 'btn-tonal' : 'btn-secondary'} sm" data-cool-prof="Sessiz">${esc(t('thermal_passive'))}</button>
          </div>
        </div>
      </div>`;
    const rb = $('thermalRefreshBtn');
    if (rb) rb.addEventListener('click', () => loadToolView('thermal', true));
    stage.querySelectorAll('[data-cool-prof]').forEach((b) => {
      b.addEventListener('click', async () => {
        try {
          const res = await api('/api/tools/fan-profile', { method: 'POST', body: { profile: b.dataset.coolProf } });
          state.toolsCache.thermal = Object.assign({}, data, { profile: res.profile || b.dataset.coolProf });
          renderThermalTool(stage, state.toolsCache.thermal);
          toast(res.message || t('btn_apply'), res.ok ? 'ok' : 'warn');
        } catch (_) { toast(t('err_request'), 'bad'); }
      });
    });
  }

  // ---- Tool 5: Drivers ----
  function renderDriversTool(stage, rep) {
    const list = rep.drivers || [];
    const checking = Boolean(state.drvChecking);
    const outCnt = rep.outdated_count ?? list.filter((d) => d.status === 'outdated' || d.update_status === 'available').length;
    const chkCnt = rep.check_count ?? list.filter((d) => d.status === 'check').length;
    const okCnt = rep.uptodate_count ?? list.filter((d) => d.status === 'uptodate').length;
    const wuBadge = rep.wu_checked
      ? `<span class="badge-pill ${rep.wu_updates_found > 0 ? 'bad' : 'ok'}">${esc(t('drv_checked_at', { ts: rep.wu_checked_at || '', n: rep.wu_updates_found || 0 }))}</span>`
      : '';

    stage.innerHTML = `
      <div class="stack-md">
        <div class="tool-toolbar">
          <div>
            <div class="title-with-ico">
              <h3>${esc(t('drv_title'))} (${rep.total_count ?? list.length})</h3>
              ${wuBadge}
            </div>
            <p class="muted sm" style="margin-top:2px;">${esc(t('drv_wu_disclaimer'))}</p>
          </div>
          <div class="head-actions">
            <button type="button" class="btn-secondary sm" id="drvRefreshBtn" ${checking ? 'disabled' : ''}>${esc(t('btn_refresh'))}</button>
            <button type="button" class="btn-primary sm" id="drvCheckWuBtn" ${checking ? 'disabled' : ''}>${esc(checking ? t('drv_checking') : t('drv_check_updates'))}</button>
          </div>
        </div>
        <div class="drv-stats-grid">
          <div class="netq-metric-tile ${outCnt > 0 ? 'tone-bad' : 'tone-ok'}">
            <span class="muted sm">${esc(t('drv_stat_outdated'))}</span>
            <strong>${outCnt}</strong>
          </div>
          <div class="netq-metric-tile ${chkCnt > 0 ? 'tone-warn' : ''}">
            <span class="muted sm">${esc(t('drv_stat_check'))}</span>
            <strong>${chkCnt}</strong>
          </div>
          <div class="netq-metric-tile tone-ok">
            <span class="muted sm">${esc(t('drv_stat_ok'))}</span>
            <strong>${okCnt}</strong>
          </div>
        </div>
        ${checking ? `
          <div class="dns-loading-box">
            <div class="dns-loading-head">
              <span class="dns-loading-spinner" aria-hidden="true"></span>
              <span>${esc(t('drv_checking'))}</span>
            </div>
            <div class="scan-bar-track dns-loading-bar"><div class="scan-bar-fill"></div></div>
          </div>` : ''}
        ${rep.wu_note ? `<div class="notice-bar warn">${esc(rep.wu_note)}</div>` : ''}
        ${rep.scan_warning ? `<div class="notice-bar warn">${esc(rep.scan_warning)}</div>` : ''}
        <div class="clean-list">
          ${list.map((d) => {
            const st = String(d.status || '').toLowerCase();
            const isAvail = d.update_status === 'available';
            const cls = (isAvail || st === 'outdated' || st === 'eski')
              ? 'bad'
              : (st === 'check' || st === 'kontrol')
                ? 'warn'
                : 'ok';
            const badgeLbl = isAvail ? t('drv_update_avail') : d.status_label;
            const curVer = d.display_version || d.version || '—';
            const curMeta = [
              d.model && d.model !== d.device_name ? d.model : '',
              d.provider,
              d.driver_date,
              d.age_label,
              d.inf_name,
            ].filter(Boolean).join(' — ');
            let latestBox = `
              <div class="drv-ver-box">
                <span class="drv-ver-lbl">${esc(t('drv_latest_lbl'))}</span>
                <span class="drv-ver-meta">${esc(t('drv_latest_unchecked'))}</span>
              </div>`;
            if (isAvail) {
              const latVer = d.latest_version || d.latest_title || '—';
              const latMeta = [d.latest_model || d.latest_title, d.latest_date].filter(Boolean).join(' — ');
              const copyPayload = d.latest_version ? `${d.latest_model || d.device_name} ${d.latest_version}` : (d.latest_title || '');
              latestBox = `
                <div class="drv-ver-box is-update">
                  <span class="drv-ver-lbl">${esc(t('drv_latest_lbl'))}</span>
                  <div class="drv-ver-val-row">
                    <span class="drv-ver-val" title="${esc(latVer)}">${esc(latVer)}</span>
                    ${copyPayload ? `<button type="button" class="drv-copy-btn" data-drv-copy="${esc(copyPayload)}">${esc(t('drv_copy_ver'))}</button>` : ''}
                  </div>
                  ${latMeta ? `<span class="drv-ver-meta" title="${esc(d.latest_title || latMeta)}">${esc(latMeta)}</span>` : ''}
                </div>`;
            } else if (d.update_status === 'up_to_date') {
              const hint = (d.priority === 0 || Number(d.age_days) >= 365)
                ? [t('drv_verify_vendor'), d.official_label].filter(Boolean).join(' — ')
                : (d.official_label || '');
              latestBox = `
                <div class="drv-ver-box is-ok">
                  <span class="drv-ver-lbl">${esc(t('drv_latest_lbl'))}</span>
                  <span class="drv-ver-val">✓ ${esc(t('drv_latest_uptodate'))}</span>
                  ${hint ? `<span class="drv-ver-meta">${esc(hint)}</span>` : ''}
                </div>`;
            }
            const openBtnCls = (isAvail || cls === 'bad') ? 'btn-tonal-danger' : 'btn-secondary';
            return `
              <div class="list-row drv-row tone-${cls}">
                <div class="row-main">
                  <div class="row-title">
                    <span>${esc(d.device_name)}</span>
                    <span class="badge-pill ${cls}">${esc(badgeLbl)}</span>
                    ${d.category ? `<span class="badge-pill">${esc(d.category)}</span>` : ''}
                  </div>
                  <div class="drv-compare">
                    <div class="drv-ver-box" title="${esc(d.hardware_id || '')}">
                      <span class="drv-ver-lbl">${esc(t('drv_current_lbl'))}</span>
                      <div class="drv-ver-val-row">
                        <span class="drv-ver-val" title="${esc(curVer)}">${esc(curVer)}</span>
                        ${d.version ? `<button type="button" class="drv-copy-btn" data-drv-copy="${esc(`${d.model || d.device_name} ${curVer}`)}">${esc(t('drv_copy_ver'))}</button>` : ''}
                      </div>
                      <span class="drv-ver-meta" title="${esc(curMeta)}">${esc(curMeta)}</span>
                    </div>
                    ${latestBox}
                  </div>
                </div>
                <div class="row-actions">
                  <button type="button" class="${openBtnCls} sm" data-drv-url="${esc(d.official_url || '')}" data-drv-lbl="${esc(d.official_label || '')}" data-drv-prov="${esc(d.provider || '')}" data-drv-dev="${esc(d.device_name || '')}" data-drv-cat="${esc(d.category || '')}">${esc(t('drv_open_official'))}</button>
                </div>
              </div>`;
          }).join('')}
        </div>
      </div>`;
    const rb = $('drvRefreshBtn');
    if (rb) rb.addEventListener('click', () => loadToolView('drivers', true));
    const cb = $('drvCheckWuBtn');
    if (cb) {
      cb.addEventListener('click', async () => {
        if (state.drvChecking) return;
        state.drvChecking = true;
        renderDriversTool(stage, rep);
        try {
          const res = await api('/api/tools/drivers/check-updates', { method: 'POST' });
          state.toolsCache.drivers = res;
          if (!res.ok && res.wu_note) toast(res.wu_note, 'warn');
        } catch (_) {
          toast(t('err_request'), 'bad');
        } finally {
          state.drvChecking = false;
          if (state.activeTool === 'drivers') {
            renderDriversTool(stage, state.toolsCache.drivers || rep);
          }
        }
      });
    }
    stage.querySelectorAll('[data-drv-copy]').forEach((b) => {
      b.addEventListener('click', async () => {
        const val = b.dataset.drvCopy || '';
        if (!val) return;
        try {
          await navigator.clipboard.writeText(val);
          toast(t('drv_copied', { v: val }), 'ok');
        } catch (_) {
          toast(val, 'ok');
        }
      });
    });
    stage.querySelectorAll('[data-drv-url]').forEach((b) => {
      b.addEventListener('click', async () => {
        try {
          const res = await api('/api/tools/driver-url', {
            method: 'POST',
            body: {
              provider: b.dataset.drvProv,
              device_name: b.dataset.drvDev,
              category: b.dataset.drvCat,
              official_url: b.dataset.drvUrl,
              official_label: b.dataset.drvLbl,
            },
          });
          toast(res.message || t('drv_open_official'), res.ok ? 'ok' : 'warn');
        } catch (_) { toast(t('err_request'), 'bad'); }
      });
    });
  }

  // ---- Tool 6: System Integrity ----
  function renderIntegrityTool(stage, rep) {
    const sum = rep.summary || {};
    const items = (sum.plain_items || []).map((it) => {
      const cls = it.severity === 'critical' ? 'bad' : it.severity === 'warn' ? 'warn' : 'ok';
      return `
        <div class="list-row">
          <div class="row-main">
            <div class="row-title"><span>${esc(it.headline)}</span><span class="badge-pill ${cls}">${esc(it.category)}</span></div>
            <div class="row-sub">${esc(it.detail)}</div>
          </div>
        </div>`;
    }).join('');
    stage.innerHTML = `
      <div class="stack-md">
        <div class="tool-toolbar">
          <div>
            <h3>${esc(sum.overall_title || t('sys_title'))}</h3>
            <p class="muted sm">${esc(sum.overall_subtitle || '')}</p>
          </div>
          <div class="row-inline">
            <button type="button" class="btn-secondary sm" id="sysRefreshBtn">${esc(t('btn_refresh'))}</button>
            <button type="button" class="btn-primary sm" id="sysSfcBtn">${esc(t('sys_run_sfc'))}</button>
          </div>
        </div>
        <div class="clean-list">${items}</div>
      </div>`;
    if ($('sysRefreshBtn')) $('sysRefreshBtn').addEventListener('click', () => loadToolView('integrity', true));
    if ($('sysSfcBtn')) $('sysSfcBtn').addEventListener('click', async () => {
      try {
        const res = await api('/api/tools/sfc', { method: 'POST' });
        toast(res.message || t('sys_run_sfc'), res.ok ? 'ok' : 'warn');
      } catch (_) { toast(t('err_request'), 'bad'); }
    });
  }

  // ---- Tool 7: Background Load ----
  function renderBloatTool(stage, rep) {
    const villains = rep.villains || [];
    stage.innerHTML = `
      <div class="stack-md">
        <div class="tool-toolbar">
          <h3>${esc(t('bloat_title'))}</h3>
          <button type="button" class="btn-secondary sm" id="bloatRefreshBtn">${esc(t('btn_refresh'))}</button>
        </div>
        <div class="dns-status-grid">
          <div class="metric-box"><span class="muted sm">${esc(t('bloat_services'))}</span><strong>${rep.running_services ?? 0}</strong></div>
          <div class="metric-box"><span class="muted sm">${esc(t('bloat_defender'))}</span><strong>${esc(rep.defender_enabled ? t('bloat_on') : t('bloat_off'))}</strong></div>
        </div>
        <div class="clean-list">
          ${villains.map((v) => `
            <div class="list-row">
              <div class="row-main">
                <div class="row-title"><span>${esc(v.name)}</span><span class="badge-pill">${esc(t('proc_count_unit', { n: v.process_count, mb: Math.round(v.ram_mb || 0) }))}</span></div>
                <div class="row-sub">${esc(v.detail)}</div>
              </div>
            </div>`).join('')}
        </div>
      </div>`;
    if ($('bloatRefreshBtn')) $('bloatRefreshBtn').addEventListener('click', () => loadToolView('bloat', true));
  }

  // ---- Tool 8: Tweaks ----
  function renderOptimizerTool(stage, snap) {
    const items = snap.items || [];
    stage.innerHTML = `
      <div class="stack-md">
        <div class="tool-toolbar">
          <div>
            <h3>${esc(t('opt_title'))}</h3>
            <p class="muted sm">${esc(snap.hardware_summary || '')}</p>
          </div>
          <div class="row-inline">
            <div class="seg-group">
              <button type="button" class="seg-btn ${state.optProfile === 'gaming' ? 'active' : ''}" data-opt-prof="gaming">${esc(t('prof_gaming'))}</button>
              <button type="button" class="seg-btn ${state.optProfile === 'balanced' ? 'active' : ''}" data-opt-prof="balanced">${esc(t('prof_balanced'))}</button>
              <button type="button" class="seg-btn ${state.optProfile === 'work' ? 'active' : ''}" data-opt-prof="work">${esc(t('prof_work'))}</button>
            </div>
            <button type="button" class="btn-primary sm" id="optApplyAllBtn">${esc(t('opt_apply_all'))}</button>
          </div>
        </div>
        <div class="clean-list">
          ${items.map((it) => `
            <div class="list-row">
              <div class="row-main">
                <div class="row-title">
                  <span>${esc(it.title)}</span>
                  <span class="badge-pill ${it.already_optimal ? 'ok' : 'blue'}">${esc(it.already_optimal ? t('opt_optimal') : it.impact_gain)}</span>
                </div>
                <div class="row-sub">${esc(it.current_state)} → <strong>${esc(it.recommended_state)}</strong></div>
              </div>
              <div class="row-actions">
                ${!it.already_optimal && it.can_auto_apply ? `<button type="button" class="btn-secondary sm" data-opt-apply="${esc(it.opt_id)}">${esc(t('btn_apply'))}</button>` : ''}
              </div>
            </div>`).join('')}
        </div>
      </div>`;
    stage.querySelectorAll('[data-opt-prof]').forEach((b) => {
      b.addEventListener('click', () => {
        state.optProfile = b.dataset.optProf;
        loadToolView('optimizer', true);
      });
    });
    const applyOpt = async (optId) => {
      try {
        const res = await api('/api/tools/optimizer/apply', { method: 'POST', body: { opt_id: optId } });
        if (res.snapshot) state.toolsCache.optimizer = res.snapshot;
        if (res.backups) state.backups = res.backups;
        renderOptimizerTool(stage, state.toolsCache.optimizer || snap);
        renderBackups();
        toast(res.message || t('btn_apply'), res.ok ? 'ok' : 'warn');
      } catch (_) { toast(t('err_request'), 'bad'); }
    };
    if ($('optApplyAllBtn')) $('optApplyAllBtn').addEventListener('click', () => applyOpt(''));
    stage.querySelectorAll('[data-opt-apply]').forEach((b) => b.addEventListener('click', () => applyOpt(b.dataset.optApply)));
  }

  // ==================== DETAILS (?) MODAL ====================
  async function openExplainModal(payload) {
    const dlg = $('explainModal');
    if (!dlg) return;
    $('explainWhatLbl').textContent = t('explain_what');
    $('explainImpactLbl').textContent = t('explain_impact');
    $('explainUndoLbl').textContent = t('explain_undo');
    $('explainModalTitle').textContent = payload.name || t('loading');
    $('explainModalCategory').textContent = '';
    $('explainSafetyBadge').textContent = '…';
    $('explainWhatTxt').textContent = t('loading');
    $('explainImpactTxt').textContent = '';
    $('explainUndoTxt').textContent = '';
    $('explainCmdPreview').classList.add('hidden');
    showModalSafe(dlg);

    try {
      const card = await api('/api/ai/explain', { method: 'POST', body: payload });
      $('explainModalTitle').textContent = card.title || payload.name || 'Details';
      $('explainModalCategory').textContent = card.category || '';
      const lvl = card.safety_level === 'protected' || card.safety_level === 'safe' ? 'ok' : card.safety_level === 'caution' ? 'warn' : 'blue';
      $('explainSafetyBadge').className = `badge-pill ${lvl}`;
      $('explainSafetyBadge').textContent = card.safety_badge || '';
      $('explainWhatTxt').textContent = card.what_is_it || '';
      $('explainImpactTxt').textContent = card.impact_if_changed || '';
      $('explainUndoTxt').textContent = card.undo_info || '';
      if (payload.command) {
        $('explainCmdPreview').textContent = payload.command;
        $('explainCmdPreview').classList.remove('hidden');
      }
    } catch (_) {
      $('explainWhatTxt').textContent = t('err_request');
    }
  }

  // ==================== DIAGNOSTIC REPORT MODAL (smoke-tested symbol) ====================
  async function openDiagnosticReportModal() {
    const dlg = $('diagReportModal');
    if (!dlg) return;
    $('diagReportPreview').textContent = t('loading');
    $('diagSaveResultBox').classList.add('hidden');
    showModalSafe(dlg);

    try {
      const rep = await api('/api/tools/diagnostic-report');
      state.diagMarkdown = rep.markdown || '';
      $('diagReportPreview').textContent = state.diagMarkdown;
      $('diagPrivacyBanner').textContent = rep.privacy_note || t('diag_sub');
      $('diagRedactionBadge').textContent = t('redacted_count', { n: rep.redactions_applied ?? 0 });
    } catch (_) {
      $('diagReportPreview').textContent = t('err_request');
    }
  }
  window.openDiagnosticReportModal = openDiagnosticReportModal;

  // ==================== SETTINGS MODAL ====================
  function updateGuardButton() {
    const txt = $('guardToggleText');
    if (txt) txt.textContent = state.guardEnabled ? t('guard_on') : t('guard_off');
  }

  async function openSettingsModal() {
    const dlg = $('appLifecycleModal');
    if (!dlg) return;
    applyColorScheme(state.colorScheme || getInitialSchemeFromMeta(), false);
    updateGuardButton();
    if ($('ecoQosEnabledChk') && state.ecoqos) {
      $('ecoQosEnabledChk').checked = Boolean(state.ecoqos.enabled);
    }
    showModalSafe(dlg);

    try {
      const lc = await api('/api/app/lifecycle');
      state.lifecycle = lc;
      if ($('appVersionBadge')) $('appVersionBadge').textContent = `v${lc.version || '0.1.0'}`;
      if ($('updateRepoInput') && lc.update_repo) $('updateRepoInput').value = lc.update_repo;
      renderAutostartState(lc.autostart);
    } catch (_) {}
  }

  function renderAutostartState(as) {
    const on = Boolean(as && as.enabled);
    if ($('autostartStatusBadge')) {
      $('autostartStatusBadge').textContent = on ? t('autostart_on') : t('autostart_off');
      $('autostartStatusBadge').className = `badge-pill ${on ? 'ok' : ''}`;
    }
    if ($('autostartToggleBtn')) {
      $('autostartToggleBtn').textContent = on ? t('btn_disable') : t('btn_enable');
      $('autostartToggleBtn').className = `${on ? 'btn-secondary' : 'btn-tonal'} sm`;
    }
  }

  // ==================== EXIT CONFIRM DIALOG (Called from desktop.rs X / Tray Exit) ====================
  async function openExitConfirm() {
    const dlg = $('exitConfirmModal');
    if (!dlg) return;
    const box = $('exitRecycleBox');
    const txt = $('exitRecycleText');
    const filesEl = $('exitRecycleFiles');
    const extraEl = $('exitRecycleExtra');
    const emptyBtn = $('exitEmptyBtn');

    dlg.classList.remove('has-recycle');
    if (box) box.classList.add('hidden');
    if (emptyBtn) emptyBtn.classList.add('hidden');

    try {
      const st = await api('/api/backups/recycle-status');
      const sc = Number(st.session_count || 0);
      const bc = Number(st.bin_count || 0);
      if (sc > 0 && bc > 0 && box && txt) {
        txt.textContent = t('exit_recycle_note', { n: sc, size: st.session_human || '0 B' });
        const samples = Array.isArray(st.sample_files) ? st.sample_files.slice(0, 5) : [];
        if (filesEl) {
          if (samples.length) {
            const more = sc > samples.length ? `<span class="exit-recycle-chip">+${sc - samples.length}</span>` : '';
            filesEl.innerHTML = samples.map((f) => `<span class="exit-recycle-chip" title="${esc(f)}">${esc(f)}</span>`).join('') + more;
            filesEl.classList.remove('hidden');
          } else {
            filesEl.classList.add('hidden');
          }
        }
        if (extraEl) {
          const hasEarlier = bc > sc || Number(st.bin_bytes || 0) > Number(st.session_bytes || 0);
          if (hasEarlier) {
            extraEl.textContent = t('exit_recycle_extra', { bn: bc, bsize: st.bin_human || '0 B' });
            extraEl.classList.remove('hidden');
          } else {
            extraEl.classList.add('hidden');
          }
        }
        box.classList.remove('hidden');
        if (emptyBtn) emptyBtn.classList.remove('hidden');
        dlg.classList.add('has-recycle');
        hydrateIcons(box);
      }
    } catch (_) {}

    showModalSafe(dlg);
  }
  window.__openExitConfirm = openExitConfirm;
  window.__openSmartDns = () => navigateTo('dns');
  window.__syncFromTray = () => { pollLive(); };

  // ==================== ANOMALIES & LIVE POLLING ====================
  window.__inspectLatestAnomaly = async () => {
    try {
      const live = await api('/api/live');
      if (Array.isArray(live.anomalies) && live.anomalies.length) {
        state.anomalies = live.anomalies;
      }
    } catch (_) {}
    const latest = (state.anomalies || [])[0];
    if (latest) {
      if (latest.action_hint) handleActionKind(latest.action_hint, latest);
      else openAnomalyInspectModal(latest);
    } else {
      navigateTo('tools', 'stutter');
    }
  };

  function renderAnomalies() {
    const stack = $('anomalyAlertStack');
    if (!stack) return;
    // Skip alerts already delivered via native Windows bottom-right toast notification
    const list = (state.anomalies || []).filter((a) => !a.os_notified).slice(0, 2);
    stack.innerHTML = list.map((a) => `
      <div class="anomaly-card">
        <div class="row-title">
          <span>${esc(a.title)}</span>
          <span class="badge-pill warn">${esc(a.metric_badge || '')}</span>
        </div>
        <div class="row-sub">${esc(a.message)}</div>
        <div class="row-actions" style="justify-content:flex-end;">
          ${a.action_hint ? `<button type="button" class="btn-secondary sm" data-anom-act="${esc(a.action_hint)}" data-anom-id="${esc(a.alert_id)}">${esc(t('btn_inspect'))}</button>` : ''}
          <button type="button" class="btn-ghost sm" data-anom-dim="${esc(a.alert_id)}">${esc(t('btn_close'))}</button>
        </div>
      </div>`).join('');
    stack.querySelectorAll('[data-anom-act]').forEach((b) => {
      b.addEventListener('click', () => {
        const alertObj = list.find((x) => x.alert_id === b.dataset.anomId) || null;
        handleActionKind(b.dataset.anomAct, alertObj);
      });
    });
    stack.querySelectorAll('[data-anom-dim]').forEach((b) => {
      b.addEventListener('click', async () => {
        try {
          const res = await api('/api/anomalies/dismiss', { method: 'POST', body: { alert_id: b.dataset.anomDim } });
          state.anomalies = res.anomalies || [];
          renderAnomalies();
        } catch (_) {}
      });
    });
  }

  async function pollLive() {
    if (document.hidden) return;
    try {
      const res = await api('/api/live');
      state.metrics = res.metrics || state.metrics;
      state.topRam = res.top_ram || state.topRam;
      if (res.specs) state.specs = res.specs;
      const wasScanning = state.isScanning;
      state.isScanning = Boolean(res.is_scanning);
      state.scanPct = res.scan_pct || 0;
      state.scanMsg = res.scan_msg || '';
      state.scanPath = res.scan_path || '';
      state.guardEnabled = Boolean(res.guard_enabled);
      const prevCapsuleId = state.activeCapsuleId;
      const prevAutoSnap = state.autoCapsule ? (state.autoCapsule.active_snapshot_id || '') : '';
      state.activeCapsuleId = res.active_capsule_id || '';
      state.originalBaseline = res.original_baseline || null;
      if (res.ecoqos) state.ecoqos = res.ecoqos;
      if (res.auto_capsule) {
        state.autoCapsule = res.auto_capsule;
        renderSmartFocus();
      }
      const nextAutoSnap = state.autoCapsule ? (state.autoCapsule.active_snapshot_id || '') : '';
      if (state.activeCapsuleId !== prevCapsuleId || nextAutoSnap !== prevAutoSnap) {
        renderModes();
      }
      state.anomalies = res.anomalies || [];

      if ((wasScanning && !state.isScanning) || (!state.scan && res.has_scan)) {
        const sr = await api('/api/scan/result');
        if (sr.scan) state.scan = sr.scan;
        if (Array.isArray(sr.cleanup_items)) {
          state.cleanupItems = sr.cleanup_items;
          syncDefaultCleanupSelection();
          renderCleanupList();
        }
        renderHome();
        if (wasScanning && !state.isScanning) {
          const sc = state.scan ? state.scan.health_score : 100;
          const doneMsg = t('scan_done_toast', { score: sc });
          finishGlobalScanBar(doneMsg);
          toast(doneMsg, 'ok');
        }
      } else {
        renderMetrics();
        if (state.isScanning) renderFindings();
        renderRestoreOriginalVisibility();
      }
      renderAnomalies();
    } catch (_) {}
  }

  // ==================== EVENT WIRING & BOOTSTRAP ====================
  function wireEvents() {
    // Settings language selector
    if ($('settingsLangSelect')) {
      $('settingsLangSelect').addEventListener('change', (e) => {
        switchLanguage(e.target.value);
      });
    }
    if ($('quickScanBtn')) {
      $('quickScanBtn').addEventListener('click', async () => {
        try {
          await api('/api/scan/start', { method: 'POST' });
          state.isScanning = true;
          state.scanPct = 8;
          state.scanMsg = t('status_scanning');
          state.scanPath = 'C:\\';
          renderMetrics();
          renderFindings();
          ensureFastScanPolling();
        } catch (_) { toast(t('err_request'), 'bad'); }
      });
    }
    if ($('appSettingsBtn')) $('appSettingsBtn').addEventListener('click', openSettingsModal);

    // Home
    if ($('kpiHealthCard')) {
      $('kpiHealthCard').addEventListener('click', () => openFixPlanModal());
      $('kpiHealthCard').addEventListener('keydown', (e) => { if (e.key === 'Enter' || e.key === ' ') openFixPlanModal(); });
    }
    if ($('openAiPlanBtn')) $('openAiPlanBtn').addEventListener('click', () => openFixPlanModal());
    if ($('restoreOriginalBtn')) $('restoreOriginalBtn').addEventListener('click', restoreOriginalBaseline);
    if ($('backupsRestoreOrigBtn')) $('backupsRestoreOrigBtn').addEventListener('click', restoreOriginalBaseline);

    // Smart Auto Performance (Smart Focus)
    setupDialog($('smartFocusModal'));
    if ($('smartFocusToggleBtn')) {
      $('smartFocusToggleBtn').addEventListener('click', async () => {
        const cur = state.autoCapsule || { enabled: false, mode: 'auto', revert_enabled: true };
        const nextOn = !cur.enabled;
        try {
          const res = await api('/api/auto-capsule/config', {
            method: 'POST',
            body: { enabled: nextOn },
          });
          if (res.auto_capsule) state.autoCapsule = res.auto_capsule;
          renderSmartFocus();
          toast(t('sf_saved_toast'), 'ok');
        } catch (_) { toast(t('err_request'), 'bad'); }
      });
    }
    if ($('smartFocusConfigBtn')) $('smartFocusConfigBtn').addEventListener('click', openSmartFocusModal);
    if ($('sfModalCloseBtn')) $('sfModalCloseBtn').addEventListener('click', () => $('smartFocusModal').close(''));
    if ($('smartFocusRevertBtn')) {
      $('smartFocusRevertBtn').addEventListener('click', async () => {
        try {
          const res = await api('/api/auto-capsule/revert-now', { method: 'POST' });
          if (res.auto_capsule) state.autoCapsule = res.auto_capsule;
          if (res.backups) state.backups = res.backups;
          state.activeCapsuleId = res.active_capsule_id || '';
          renderHome();
          renderBackups();
          toast(res.message || t('restored_orig_ok'), res.ok ? 'ok' : 'warn');
        } catch (_) { toast(t('err_request'), 'bad'); }
      });
    }
    if ($('sfModeSelect')) {
      $('sfModeSelect').addEventListener('change', async (e) => {
        try {
          const res = await api('/api/auto-capsule/config', { method: 'POST', body: { mode: e.target.value } });
          if (res.auto_capsule) state.autoCapsule = res.auto_capsule;
          renderSmartFocus();
          toast(t('sf_saved_toast'), 'ok');
        } catch (_) { toast(t('err_request'), 'bad'); }
      });
    }
    if ($('sfAutoRevertChk')) {
      $('sfAutoRevertChk').addEventListener('change', async (e) => {
        try {
          const res = await api('/api/auto-capsule/config', { method: 'POST', body: { revert_enabled: e.target.checked } });
          if (res.auto_capsule) state.autoCapsule = res.auto_capsule;
          renderSmartFocus();
          toast(t('sf_saved_toast'), 'ok');
        } catch (_) { toast(t('err_request'), 'bad'); }
      });
    }
    if ($('sfAddCustomAppBtn')) {
      $('sfAddCustomAppBtn').addEventListener('click', async () => {
        const inp = $('sfCustomAppInput');
        const raw = (inp ? inp.value : '').trim();
        if (!raw) return;
        const normalized = raw.toLowerCase().endsWith('.exe') ? raw : `${raw}.exe`;
        const cur = state.customApps || [];
        if (cur.some((x) => x.toLowerCase() === normalized.toLowerCase())) {
          if (inp) inp.value = '';
          return;
        }
        const next = [...cur, normalized];
        try {
          const res = await api('/api/apps/custom', { method: 'POST', body: { apps: next } });
          state.customApps = res.custom_apps || next;
          if (inp) inp.value = '';
          renderSmartFocusCustomApps();
          toast(t('sf_saved_toast'), 'ok');
        } catch (_) { toast(t('err_request'), 'bad'); }
      });
    }

    document.querySelectorAll('[data-quick-nav]').forEach((b) => {
      b.addEventListener('click', () => navigateTo(b.dataset.quickNav));
    });
    document.querySelectorAll('[data-quick-tool]').forEach((b) => {
      b.addEventListener('click', () => navigateTo('tools', b.dataset.quickTool));
    });

    // Left sidebar navigation & separated Apps/System sub-tabs
    document.querySelectorAll('.side-nav .nav-btn').forEach((b) => {
      b.addEventListener('click', () => navigateTo(b.dataset.nav));
    });
    document.querySelectorAll('#toolsSubTabs .tab-btn').forEach((b) => {
      b.addEventListener('click', () => {
        const tool = b.dataset.tool;
        const navKey = toolToSidebarNav(tool);
        state.activeNav = navKey;
        document.querySelectorAll('.side-nav .nav-btn').forEach((nb) => {
          nb.classList.toggle('active', nb.dataset.nav === navKey);
        });
        syncToolsSubTabsForGroup(navKey);
        loadToolView(tool, false);
      });
    });

    // DNS & Network buttons
    if ($('dnsFlushBtn')) {
      $('dnsFlushBtn').addEventListener('click', async () => {
        try {
          const res = await api('/api/dns/flush', { method: 'POST' });
          toast(res.message || t('btn_dns_flush'), res.ok ? 'ok' : 'warn');
        } catch (_) { toast(t('err_request'), 'bad'); }
      });
    }
    if ($('dnsBenchBtn')) {
      $('dnsBenchBtn').addEventListener('click', () => runDnsBenchmark(false));
    }
    const revertDns = async (toAuto) => {
      try {
        const res = await api('/api/dns/revert', { method: 'POST', body: { to_auto: toAuto } });
        if (res.status) state.dnsStatus = res.status;
        if (res.backups) state.backups = res.backups;
        renderDnsView();
        renderBackups();
        toast(res.message || t('btn_restore'), res.ok ? 'ok' : 'warn');
      } catch (_) { toast(t('err_request'), 'bad'); }
    };
    if ($('dnsRevertSnapBtn')) $('dnsRevertSnapBtn').addEventListener('click', () => revertDns(false));
    if ($('dnsRevertAutoBtn')) $('dnsRevertAutoBtn').addEventListener('click', () => revertDns(true));

    if ($('netQualityTestBtn')) {
      $('netQualityTestBtn').addEventListener('click', async () => {
        const btn = $('netQualityTestBtn');
        btn.disabled = true;
        if ($('netQualityStatusPill')) $('netQualityStatusPill').textContent = t('dns_testing');
        try {
          state.netQuality = await api('/api/network/quality/test', { method: 'POST', body: { scan_all: true, run_bufferbloat: true } });
          if ($('netQualityStatusPill')) $('netQualityStatusPill').textContent = state.netQuality.tested_at || t('netq_ready_pill');
          renderNetworkQuality();
        } catch (_) { toast(t('err_request'), 'bad'); }
        finally { btn.disabled = false; }
      });
    }
    if ($('netLatencyApplyBtn')) {
      $('netLatencyApplyBtn').addEventListener('click', async () => {
        try {
          const res = await api('/api/network/latency/apply', { method: 'POST' });
          if (res.status && state.dnsStatus) state.dnsStatus.network_latency = res.status;
          if (res.backups) state.backups = res.backups;
          renderNetworkQuality(res.status);
          renderBackups();
          toast(res.message || t('btn_apply'), res.ok ? 'ok' : 'warn');
        } catch (_) { toast(t('err_request'), 'bad'); }
      });
    }
    if ($('netLatencyRevertBtn')) {
      $('netLatencyRevertBtn').addEventListener('click', async () => {
        try {
          const res = await api('/api/network/latency/revert', { method: 'POST', body: { to_defaults: false } });
          if (res.status && state.dnsStatus) state.dnsStatus.network_latency = res.status;
          if (res.backups) state.backups = res.backups;
          renderNetworkQuality(res.status);
          renderBackups();
          toast(res.message || t('btn_restore'), res.ok ? 'ok' : 'warn');
        } catch (_) { toast(t('err_request'), 'bad'); }
      });
    }

    // Storage tabs & buttons
    document.querySelectorAll('[data-clean-tab]').forEach((b) => {
      b.addEventListener('click', () => renderCleanupTab(b.dataset.cleanTab, false));
    });
    if ($('cleanupSelectAllBtn')) {
      $('cleanupSelectAllBtn').addEventListener('click', () => {
        const all = (state.cleanupItems || []).filter((i) => !i.is_cookie && Number(i.total_bytes) > 0);
        const allSelected = all.every((i) => state.selectedCleanupIds.has(i.item_id));
        if (allSelected) state.selectedCleanupIds.clear();
        else all.forEach((i) => state.selectedCleanupIds.add(i.item_id));
        renderCleanupList();
      });
    }
    if ($('cleanupScanBtn')) {
      $('cleanupScanBtn').addEventListener('click', async () => {
        const btn = $('cleanupScanBtn');
        btn.disabled = true;
        btn.classList.add('is-spinning');
        state.localScanActive = true;
        updateGlobalScanBar(true, 18, t('scan_c_starting'), 'C:\\');
        try {
          const res = await api('/api/cleanup/scan');
          state.cleanupItems = res.items || [];
          if (res.backups) state.backups = res.backups;
          syncDefaultCleanupSelection();
          renderCleanupList();
          renderBackups();
          updateGlobalScanBar(true, 62, t('scan_c_starting'), 'C:\\');

          if (state.activeCleanTab === 'storage') {
            await loadStorageRadar(true);
          } else if (state.activeCleanTab === 'downloads') {
            await loadDownloadsLifecycle(true);
          } else if (state.activeCleanTab === 'devdisks') {
            await loadDevDisks(true);
          }

          await new Promise((r) => setTimeout(r, 260));
          const doneMsg = t('scan_c_done_toast', { n: state.cleanupItems.length });
          state.localScanActive = false;
          if (!state.isScanning) {
            finishGlobalScanBar(doneMsg);
            toast(doneMsg, 'ok');
          }
        } catch (_) {
          state.localScanActive = false;
          updateGlobalScanBar(false, 0, '', '');
          toast(t('err_request'), 'bad');
        } finally {
          btn.disabled = false;
          btn.classList.remove('is-spinning');
        }
      });
    }
    if ($('cleanupRunBtn')) {
      $('cleanupRunBtn').addEventListener('click', async () => {
        const ids = Array.from(state.selectedCleanupIds);
        if (!ids.length) return;
        const btn = $('cleanupRunBtn');
        btn.disabled = true;
        btn.textContent = t('btn_cleaning');
        try {
          const res = await api('/api/cleanup/clean', { method: 'POST', body: { item_ids: ids } });
          if (res.items) { state.cleanupItems = res.items; syncDefaultCleanupSelection(); }
          if (res.backups) state.backups = res.backups;
          renderCleanupList();
          renderBackups();
          const msg = res.message || (res.ok ? `${res.freed_human} (${res.moved})` : t('recycled_none'));
          if ($('cleanupFeedback')) $('cleanupFeedback').textContent = msg;
          toast(msg, res.ok ? 'ok' : 'warn');
        } catch (_) {
          toast(t('err_request'), 'bad');
        } finally {
          btn.textContent = t('btn_clean_now');
          updateCleanupSummary();
        }
      });
    }
    const undoCleanup = async () => {
      try {
        const res = await api('/api/cleanup/restore', { method: 'POST', body: {} });
        if (res.items) { state.cleanupItems = res.items; syncDefaultCleanupSelection(); }
        if (res.backups) state.backups = res.backups;
        renderCleanupList();
        renderBackups();
        toast(res.message || t('btn_undo'), res.ok ? 'ok' : 'warn');
      } catch (_) { toast(t('err_request'), 'bad'); }
    };
    if ($('cleanupUndoTopBtn')) $('cleanupUndoTopBtn').addEventListener('click', undoCleanup);
    if ($('cleanupUndoFooterBtn')) $('cleanupUndoFooterBtn').addEventListener('click', undoCleanup);

    if ($('dlSelectAllBtn')) {
      $('dlSelectAllBtn').addEventListener('click', () => {
        state.selectedDownloadIds = new Set((state.downloads || []).filter((d) => !d.protected).map((d) => d.item_id));
        renderDownloadsList();
      });
    }
    if ($('dlClearSelBtn')) {
      $('dlClearSelBtn').addEventListener('click', () => {
        state.selectedDownloadIds.clear();
        renderDownloadsList();
      });
    }
    if ($('dlSelectRecBtn')) {
      $('dlSelectRecBtn').addEventListener('click', () => {
        state.selectedDownloadIds = new Set((state.downloads || []).filter((d) => d.default_selected && !d.protected).map((d) => d.item_id));
        renderDownloadsList();
      });
    }
    if ($('dlRefreshBtn')) $('dlRefreshBtn').addEventListener('click', () => loadDownloadsLifecycle(true));
    const runRecycleSelectedDownloads = async () => {
      const targets = (state.downloads || []).filter((d) => state.selectedDownloadIds.has(d.item_id) && !d.protected);
      if (!targets.length) return;
      const topBtn = $('dlCleanTopBtn');
      const botBtn = $('recycleDownloadsBtn');
      if (topBtn) { topBtn.disabled = true; topBtn.textContent = t('btn_cleaning'); }
      if (botBtn) { botBtn.disabled = true; botBtn.textContent = t('btn_cleaning'); }
      try {
        const res = await api('/api/downloads/recycle', {
          method: 'POST',
          body: {
            item_ids: targets.map((d) => d.item_id),
            paths: targets.map((d) => d.path),
            min_days: state.dlMinDays,
          },
        });
        state.downloads = res.items || [];
        state.selectedDownloadIds.clear();
        if (res.backups) state.backups = res.backups;
        renderDownloadsList();
        renderBackups();
        const msg = res.ok
          ? t('recycled_summary', { n: res.moved || 0, size: res.freed_human || '0 B' })
          : t('recycled_none');
        if ($('dlFeedback')) $('dlFeedback').textContent = msg;
        toast(msg, res.ok ? 'ok' : 'warn');
      } catch (_) {
        toast(t('err_request'), 'bad');
        renderDownloadsList();
      }
    };
    if ($('dlCleanTopBtn')) $('dlCleanTopBtn').addEventListener('click', runRecycleSelectedDownloads);
    if ($('recycleDownloadsBtn')) $('recycleDownloadsBtn').addEventListener('click', runRecycleSelectedDownloads);
    if ($('devDisksRefreshBtn')) $('devDisksRefreshBtn').addEventListener('click', () => loadDevDisks(true));

    // Backups buttons
    if ($('createManualSnapBtn')) {
      $('createManualSnapBtn').addEventListener('click', async () => {
        try {
          const res = await api('/api/backups/create', { method: 'POST' });
          if (res.backups) state.backups = res.backups;
          renderBackups();
          toast(t('btn_manual_snap'), 'ok');
        } catch (_) { toast(t('err_request'), 'bad'); }
      });
    }
    if ($('openRecycleBinBtn')) {
      $('openRecycleBinBtn').addEventListener('click', () => api('/api/backups/open-recycle', { method: 'POST' }).catch(() => {}));
    }

    // Topic ? buttons
    document.querySelectorAll('[data-explain-topic]').forEach((b) => {
      b.addEventListener('click', () => openExplainModal({ topic: b.dataset.explainTopic }));
    });

    // Modals setup
    setupDialog($('aiModal'));
    setupDialog($('dryRunModal'));
    setupDialog($('explainModal'));
    setupDialog($('diagReportModal'));
    setupDialog($('appLifecycleModal'));
    if ($('exitOpenRecycleBtn')) {
      $('exitOpenRecycleBtn').addEventListener('click', () => {
        api('/api/backups/open-recycle', { method: 'POST' }).catch(() => {});
      });
    }
    setupDialog($('exitConfirmModal'), async (rv) => {
      if (rv === 'empty_exit') {
        await api('/api/backups/empty-recycle', { method: 'POST' }).catch(() => {});
        await api('/api/window/confirm-exit', { method: 'POST' }).catch(() => {});
      } else if (rv === 'yes') {
        await api('/api/window/confirm-exit', { method: 'POST' }).catch(() => {});
      }
    });

    if ($('aiModalCloseBtn')) $('aiModalCloseBtn').addEventListener('click', () => $('aiModal').close(''));
    if ($('aiModalRunBtn')) $('aiModalRunBtn').onclick = executePendingFixes;
    if ($('dryRunCloseBtn')) $('dryRunCloseBtn').addEventListener('click', () => $('dryRunModal').close(''));
    if ($('dryRunApplyBtn')) $('dryRunApplyBtn').addEventListener('click', applyConfirmedMode);
    if ($('uninstModalCloseBtn')) $('uninstModalCloseBtn').addEventListener('click', () => $('uninstallerModal').close(''));
    if ($('uninstRescanBtn')) $('uninstRescanBtn').addEventListener('click', rescanCurrentUninstallerModal);
    if ($('uninstPurgeBtn')) $('uninstPurgeBtn').addEventListener('click', executeUninstallerPurge);
    document.addEventListener('click', (e) => {
      if (!e.target.closest || !e.target.closest('#geekCtxMenu')) closeGeekContextMenu();
    });
    document.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') closeGeekContextMenu();
    });
    if ($('explainCloseBtn')) $('explainCloseBtn').addEventListener('click', () => $('explainModal').close(''));
    if ($('diagCloseBtn')) $('diagCloseBtn').addEventListener('click', () => $('diagReportModal').close(''));
    if ($('diagCopyBtn')) {
      $('diagCopyBtn').addEventListener('click', async () => {
        try {
          await navigator.clipboard.writeText(state.diagMarkdown || '');
          toast(t('diag_copied'), 'ok');
        } catch (_) { toast(t('err_request'), 'warn'); }
      });
    }
    if ($('diagSaveBtn')) {
      $('diagSaveBtn').addEventListener('click', async () => {
        try {
          const res = await api('/api/tools/diagnostic-report/save', { method: 'POST', body: { markdown: state.diagMarkdown } });
          const box = $('diagSaveResultBox');
          if (box) {
            box.textContent = res.message || res.path || '';
            box.className = `notice-bar ${res.ok ? 'ok' : 'warn'}`;
          }
        } catch (_) { toast(t('err_request'), 'bad'); }
      });
    }

    // Settings controls
    document.querySelectorAll('#colorSchemeSwitch .seg-btn').forEach((b) => {
      b.addEventListener('click', () => applyColorScheme(b.dataset.scheme, true));
    });
    if ($('guardToggleBtn')) {
      $('guardToggleBtn').addEventListener('click', async () => {
        try {
          const res = await api('/api/anomalies/toggle', { method: 'POST', body: {} });
          state.guardEnabled = Boolean(res.guard_enabled);
          updateGuardButton();
        } catch (_) { toast(t('err_request'), 'bad'); }
      });
    }
    if ($('autostartToggleBtn')) {
      $('autostartToggleBtn').addEventListener('click', async () => {
        const cur = Boolean(state.lifecycle && state.lifecycle.autostart && state.lifecycle.autostart.enabled);
        try {
          const res = await api('/api/app/autostart', { method: 'POST', body: { enable: !cur } });
          if (state.lifecycle) state.lifecycle.autostart = res.autostart;
          renderAutostartState(res.autostart);
          toast(res.message || t('set_autostart_title'), res.ok ? 'ok' : 'warn');
        } catch (_) { toast(t('err_request'), 'bad'); }
      });
    }
    if ($('ecoQosEnabledChk')) {
      $('ecoQosEnabledChk').addEventListener('change', async (e) => {
        try {
          const res = await api('/api/ecoqos/config', { method: 'POST', body: { enabled: e.target.checked } });
          if (res.ecoqos) state.ecoqos = res.ecoqos;
        } catch (_) { toast(t('err_request'), 'bad'); }
      });
    }
    if ($('checkUpdateBtn')) {
      $('checkUpdateBtn').addEventListener('click', async () => {
        const repo = ($('updateRepoInput') && $('updateRepoInput').value || '').trim();
        const box = $('updateResultBox');
        if (box) { box.textContent = t('loading'); box.className = 'notice-bar'; }
        try {
          const res = await api('/api/app/update-check', { method: 'POST', body: { repo } });
          if (box) {
            box.textContent = res.message || res.status || '';
            box.className = `notice-bar ${res.status === 'update_available' ? 'ok' : ''}`;
          }
        } catch (_) {
          if (box) { box.textContent = t('err_request'); box.className = 'notice-bar warn'; }
        }
      });
    }
    if ($('openDiagFromSettingsBtn')) {
      $('openDiagFromSettingsBtn').addEventListener('click', () => {
        $('appLifecycleModal').close('');
        openDiagnosticReportModal();
      });
    }
    if ($('appLifecycleCloseBtn')) $('appLifecycleCloseBtn').addEventListener('click', () => $('appLifecycleModal').close(''));
  }

  async function bootstrap() {
    applyColorScheme(getInitialSchemeFromMeta(), false);
    hydrateIcons(document);
    wireEvents();

    try {
      const boot = await api('/api/bootstrap');
      state.lang = SUPPORTED_LANGS.has(boot.lang) ? boot.lang : 'en';
      state.langPref = boot.lang_pref || 'auto';
      if (boot.color_scheme) applyColorScheme(boot.color_scheme, false);
      if (boot.capsule_prefs && typeof boot.capsule_prefs === 'object') state.capsulePrefs = boot.capsule_prefs;
      if (boot.ai_profile) state.optProfile = boot.ai_profile;
      state.activeCapsuleId = boot.active_capsule_id || '';
      state.lastCapsuleSummary = boot.last_capsule_summary || '';
      state.originalBaseline = boot.original_baseline || null;
      state.capsules = boot.capsules || [];
      state.metrics = boot.metrics || [];
      state.specs = boot.specs || null;
      state.scan = boot.scan || null;
      state.isScanning = Boolean(boot.is_scanning);
      state.scanPct = boot.scan_pct || 0;
      state.scanMsg = boot.scan_msg || '';
      state.cleanupItems = boot.cleanup_items || [];
      syncDefaultCleanupSelection();
      if (boot.backups) state.backups = boot.backups;
      state.guardEnabled = Boolean(boot.guard_enabled);
      state.anomalies = boot.anomalies || [];
      state.ecoqos = boot.ecoqos || null;
      state.autoCapsule = boot.auto_capsule || null;
      state.customApps = Array.isArray(boot.custom_apps) ? boot.custom_apps : [];

      applyI18n();
      renderHome();
      renderCleanupList();
      renderBackups();
      renderAnomalies();
      if (state.isScanning) ensureFastScanPolling();
    } catch (_) {
      applyI18n();
    }

    setInterval(pollLive, 2000);
    document.addEventListener('visibilitychange', () => {
      if (!document.hidden) pollLive();
    });
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', bootstrap);
  } else {
    bootstrap();
  }
})();
