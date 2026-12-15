/**
 * Core Optimizer — Unified Theme-Reactive Duotone Line Icon Pack (100% Offline SVG)
 * Every icon shares identical stroke weight (1.75), rounded geometry, and subtle duotone fill
 * using `currentColor`, so all icons adapt seamlessly to Good (Green) / Medium (Orange) / Bad (Red) themes.
 */
(() => {
  'use strict';

  const PATHS = {
    // Brand & Core Navigation
    'co-logo':
      '<path d="M10.64 8.67A4.22 4.22 0 1 0 11.03 14.99L13.67 12.34" stroke-width="2.15" stroke-linecap="butt" fill="none"/><path d="M13.36 15.33A4.22 4.22 0 1 0 12.97 9.01L10.33 11.66" stroke-width="2.15" stroke-linecap="butt" fill="none"/>',
    sparkle:
      '<path d="M12 2.5L14.3 8.8L20.5 11.2L14.3 13.5L12 19.8L9.7 13.5L3.5 11.2L9.7 8.8Z" fill="currentColor" fill-opacity="0.16"/><path d="M19 4v3M17.5 5.5h3M5 17v2.5M3.8 18.25h2.4"/>',
    globe:
      '<circle cx="12" cy="12" r="9" fill="currentColor" fill-opacity="0.14"/><ellipse cx="12" cy="12" rx="4" ry="9"/><path d="M3.5 9h17M3.5 15h17"/>',
    disk:
      '<rect x="3" y="4" width="18" height="16" rx="3" fill="currentColor" fill-opacity="0.14"/><path d="M3 14h18"/><circle cx="16.5" cy="17" r="1" fill="currentColor"/><path d="M7 17h4"/>',
    history:
      '<path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3.5V8h4.5"/><path d="M12 7.5v4.5l3 1.8"/>',
    bot:
      '<rect x="4" y="7" width="16" height="12" rx="4" fill="currentColor" fill-opacity="0.15"/><path d="M12 3v4M9 12.5h.01M15 12.5h.01M9.5 16h5"/><path d="M2 12h2M20 12h2"/>',
    sliders:
      '<path d="M4 6h16M4 12h16M4 18h16"/><circle cx="9" cy="6" r="2.2" fill="currentColor" fill-opacity="0.22"/><circle cx="16" cy="12" r="2.2" fill="currentColor" fill-opacity="0.22"/><circle cx="11" cy="18" r="2.2" fill="currentColor" fill-opacity="0.22"/>',
    apps:
      '<rect x="3.5" y="3.5" width="7" height="7" rx="1.8" fill="currentColor" fill-opacity="0.16"/><rect x="13.5" y="3.5" width="7" height="7" rx="1.8" fill="currentColor" fill-opacity="0.16"/><rect x="3.5" y="13.5" width="7" height="7" rx="1.8" fill="currentColor" fill-opacity="0.16"/><rect x="13.5" y="13.5" width="7" height="7" rx="1.8" fill="currentColor" fill-opacity="0.16"/>',

    // Header & Playback
    bell:
      '<path d="M18 15H6c1.2-1.4 1.8-3 1.8-5a4.2 4.2 0 1 1 8.4 0c0 2 .6 3.6 1.8 5Z" fill="currentColor" fill-opacity="0.15"/><path d="M10 18.5a2 2 0 0 0 4 0"/>',
    pause:
      '<rect x="6" y="4.5" width="4" height="15" rx="1.4" fill="currentColor" fill-opacity="0.18"/><rect x="14" y="4.5" width="4" height="15" rx="1.4" fill="currentColor" fill-opacity="0.18"/>',
    play:
      '<path d="M7 5.2L19 12L7 18.8Z" fill="currentColor" fill-opacity="0.18"/>',
    refresh:
      '<path d="M20 11a8 8 0 0 0-14.6-4.5L3 9"/><path d="M3 4v5h5"/><path d="M4 13a8 8 0 0 0 14.6 4.5L21 15"/><path d="M21 20v-5h-5"/>',

    // Capsules
    gamepad:
      '<path d="M6.5 8h11a4.5 4.5 0 0 1 4.4 5.4l-.8 3.6a2.5 2.5 0 0 1-4.1 1.3L14.8 16h-5.6L7 18.3a2.5 2.5 0 0 1-4.1-1.3l-.8-3.6A4.5 4.5 0 0 1 6.5 8Z" fill="currentColor" fill-opacity="0.14"/><path d="M8 10.5v3M6.5 12h3"/><circle cx="15.5" cy="11.2" r="0.8" fill="currentColor"/><circle cx="17.5" cy="12.8" r="0.8" fill="currentColor"/>',
    leaf:
      '<path d="M19.5 4.5C12 4.5 5.5 8.5 5.5 16.5c0 1.2.2 2.2.5 3 8 0 13.5-4.5 13.5-15Z" fill="currentColor" fill-opacity="0.16"/><path d="M5.5 19.5L13.5 11.5"/>',
    film:
      '<rect x="3" y="5" width="18" height="14" rx="2.5" fill="currentColor" fill-opacity="0.14"/><path d="M7 5v14M17 5v14M3 9.5h4M3 14.5h4M17 9.5h4M17 14.5h4"/>',
    laptop:
      '<rect x="4" y="5" width="16" height="11" rx="2" fill="currentColor" fill-opacity="0.14"/><path d="M2.5 19h19"/>',
    puzzle:
      '<path d="M9 4a2 2 0 1 1 4 0h3.5A1.5 1.5 0 0 1 18 5.5V9a2 2 0 1 1 0 4v3.5a1.5 1.5 0 0 1-1.5 1.5H13a2 2 0 1 0-4 0H5.5A1.5 1.5 0 0 1 4 16.5V13a2 2 0 1 0 0-4V5.5A1.5 1.5 0 0 1 5.5 4H9Z" fill="currentColor" fill-opacity="0.14"/>',

    // Telemetry & Hardware
    cpu:
      '<rect x="6.5" y="6.5" width="11" height="11" rx="2" fill="currentColor" fill-opacity="0.15"/><rect x="9.5" y="9.5" width="5" height="5" rx="0.8"/><path d="M9.5 3.5v3M14.5 3.5v3M9.5 17.5v3M14.5 17.5v3M3.5 9.5h3M3.5 14.5h3M17.5 9.5h3M17.5 14.5h3"/>',
    ram:
      '<rect x="3" y="7" width="18" height="9" rx="2" fill="currentColor" fill-opacity="0.14"/><path d="M7 10.5v2M10.3 10.5v2M13.7 10.5v2M17 10.5v2M6 16v2.5M10 16v2.5M14 16v2.5M18 16v2.5"/>',
    gpu:
      '<rect x="2.5" y="6" width="19" height="11" rx="2.4" fill="currentColor" fill-opacity="0.15"/><circle cx="8.5" cy="11.5" r="2.7"/><circle cx="15.5" cy="11.5" r="2.7"/><circle cx="8.5" cy="11.5" r="0.7" fill="currentColor"/><circle cx="15.5" cy="11.5" r="0.7" fill="currentColor"/><path d="M5.5 17v2.5M9 17v2.5M14.5 17v2.5M2.5 8.5V4.5"/>',
    motherboard:
      '<rect x="3.5" y="3.5" width="17" height="17" rx="2.5" fill="currentColor" fill-opacity="0.14"/><rect x="6.5" y="6.5" width="5.5" height="5.5" rx="1"/><path d="M15 6.5v6M17.5 6.5v6M6.5 15.5h8M6.5 18h5.5M15.5 16.5h2"/>',
    bios:
      '<rect x="6" y="6" width="12" height="12" rx="2.2" fill="currentColor" fill-opacity="0.16"/><circle cx="12" cy="12" r="2.4"/><path d="M12 9.6V8.5M12 15.5v-1.1M9.6 12H8.5M15.5 12h-1.1M9 3.5V6M12 3.5V6M15 3.5V6M9 18v2.5M12 18v2.5M15 18v2.5M3.5 9H6M3.5 15H6M18 9h2.5M18 15h2.5"/>',
    os:
      '<rect x="3.5" y="3.5" width="7.5" height="7.5" rx="1.6" fill="currentColor" fill-opacity="0.18"/><rect x="13" y="3.5" width="7.5" height="7.5" rx="1.6" fill="currentColor" fill-opacity="0.14"/><rect x="3.5" y="13" width="7.5" height="7.5" rx="1.6" fill="currentColor" fill-opacity="0.14"/><rect x="13" y="13" width="7.5" height="7.5" rx="1.6" fill="currentColor" fill-opacity="0.18"/>',
    thermometer:
      '<path d="M14 14.2V5.5a2 2 0 1 0-4 0v8.7a4 4 0 1 0 4 0Z" fill="currentColor" fill-opacity="0.15"/><circle cx="12" cy="17" r="1.5" fill="currentColor"/><path d="M12 10v5.5"/>',
    target:
      '<circle cx="12" cy="12" r="8.5" fill="currentColor" fill-opacity="0.12"/><circle cx="12" cy="12" r="4.8"/><circle cx="12" cy="12" r="1.4" fill="currentColor"/>',
    shield:
      '<path d="M12 3l7.5 3v5.5c0 4.6-3.2 8.2-7.5 9.5-4.3-1.3-7.5-4.9-7.5-9.5V6L12 3Z" fill="currentColor" fill-opacity="0.15"/>',
    'shield-check':
      '<path d="M12 3l7.5 3v5.5c0 4.6-3.2 8.2-7.5 9.5-4.3-1.3-7.5-4.9-7.5-9.5V6L12 3Z" fill="currentColor" fill-opacity="0.15"/><path d="M9 12.2l2.1 2.1 4.2-4.4"/>',
    bolt:
      '<path d="M13.2 2.8L5.2 13h5.8l-1.2 8.2L18.8 11H13l.2-8.2Z" fill="currentColor" fill-opacity="0.16"/>',
    heart:
      '<path d="M12 20s-7.5-4.6-8.5-9.5C2.8 7 5.2 4.5 8 4.5c1.8 0 3.2.9 4 2.2.8-1.3 2.2-2.2 4-2.2 2.8 0 5.2 2.5 4.5 6C19.5 15.4 12 20 12 20Z" fill="currentColor" fill-opacity="0.14"/><path d="M7.5 12h2.3l1.2-2.4 2 4.4 1.3-2h2.2"/>',

    // Tools & Actions
    bulb:
      '<path d="M9 18h6M10 21h4M8.5 14.5c-1.5-1.1-2.5-2.8-2.5-4.8a6 6 0 1 1 12 0c0 2-1 3.7-2.5 4.8-.6.5-1 1.2-1 2v.5h-5v-.5c0-.8-.4-1.5-1-2Z" fill="currentColor" fill-opacity="0.15"/>',
    eye:
      '<path d="M2.5 12S6 6 12 6s9.5 6 9.5 6-3.5 6-9.5 6S2.5 12 2.5 12Z" fill="currentColor" fill-opacity="0.14"/><circle cx="12" cy="12" r="2.7" fill="currentColor" fill-opacity="0.22"/>',
    trash:
      '<path d="M4 7h16M9.5 4h5M6.5 7l1 12.5a1.5 1.5 0 0 0 1.5 1.5h6a1.5 1.5 0 0 0 1.5-1.5L17.5 7" fill="currentColor" fill-opacity="0.14"/><path d="M10 11v6M14 11v6"/>',
    broom:
      '<path d="M15.5 3.5l5 5-4 4-5-5 4-4Z" fill="currentColor" fill-opacity="0.14"/><path d="M11.5 7.5L4 15l5 5 7.5-7.5"/><path d="M6.5 17.5l2-2M9 19l2-2"/>',
    copy:
      '<rect x="9" y="9" width="11" height="11" rx="2" fill="currentColor" fill-opacity="0.15"/><path d="M5 15H4.5A1.5 1.5 0 0 1 3 13.5v-9A1.5 1.5 0 0 1 4.5 3h9A1.5 1.5 0 0 1 15 4.5V5"/>',
    download:
      '<path d="M12 4v11M7.5 11.5L12 16l4.5-4.5"/><path d="M4 18.5h16" stroke-width="2"/>',
    driver:
      '<circle cx="12" cy="12" r="3" fill="currentColor" fill-opacity="0.18"/><path d="M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3h.1a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8v.1a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1Z"/>',
    radar:
      '<circle cx="12" cy="12" r="9" fill="currentColor" fill-opacity="0.12"/><path d="M12 12l5.2-5.2"/><circle cx="12" cy="12" r="4.5"/><circle cx="12" cy="12" r="1.2" fill="currentColor"/>',
    trophy:
      '<path d="M8 4h8v5a4 4 0 0 1-8 0V4Z" fill="currentColor" fill-opacity="0.16"/><path d="M8 6H5a2 2 0 0 0 0 4h3M16 6h3a2 2 0 0 1 0 4h-3M12 13v4M8.5 20h7"/>',
    medal:
      '<circle cx="12" cy="14" r="5" fill="currentColor" fill-opacity="0.16"/><path d="M9 4l3 5 3-5M12 12.2v3.6"/>',
    alert:
      '<path d="M12 3.5L21 19.5H3L12 3.5Z" fill="currentColor" fill-opacity="0.16"/><path d="M12 9.5v4.5M12 17h.01"/>',
    link:
      '<path d="M10 13a4.5 4.5 0 0 0 6.4 0l2-2a4.5 4.5 0 0 0-6.4-6.4L10.8 5.8"/><path d="M14 11a4.5 4.5 0 0 0-6.4 0l-2 2a4.5 4.5 0 0 0 6.4 6.4l1.2-1.2"/>',
    calendar:
      '<rect x="3.5" y="5" width="17" height="15.5" rx="2.5" fill="currentColor" fill-opacity="0.14"/><path d="M3.5 9.5h17M8 3v3.5M16 3v3.5"/>',
    check:
      '<path d="M5 12.5l4.5 4.5L19 7.5"/>',
    close:
      '<path d="M6 6l12 12M18 6L6 18"/>',
    plus:
      '<path d="M12 5v14M5 12h14"/>',
    send:
      '<path d="M21 3L10 14M21 3l-6.5 18-3.5-7.5L3.5 10 21 3Z" fill="currentColor" fill-opacity="0.15"/>',
    'arrow-right':
      '<path d="M5 12h14M13 6l6 6-6 6"/>',
    'chevron-right':
      '<path d="M9 6l6 6-6 6"/>',
    'chevron-down':
      '<path d="M6 9l6 6 6-6"/>',
    external:
      '<path d="M14 4h6v6M10 14L20 4"/><path d="M18 13v5a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h5"/>',
  };

  function ci(name, extraClass = '') {
    const body = PATHS[name] || PATHS.sparkle;
    const cls = extraClass ? `ci ${extraClass}` : 'ci';
    return `<svg class="${cls}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${body}</svg>`;
  }

  function hydrateIcons(root = document) {
    const nodes = root.querySelectorAll('i[data-ci]');
    for (const el of nodes) {
      const name = el.getAttribute('data-ci');
      const sz = el.getAttribute('data-ci-size') || '';
      el.innerHTML = ci(name, sz);
      el.classList.add('ci-host');
    }
  }

  function capsuleIcon(cid, extraClass = '') {
    const map = {
      gaming: 'gamepad',
      balanced: 'leaf',
      editing: 'film',
      workstation: 'laptop',
      custom: 'puzzle',
    };
    return ci(map[cid] || 'bolt', extraClass);
  }

  function quickHealthIcon(catId, extraClass = '') {
    const map = {
      cache: 'broom',
      duplicates: 'copy',
      performance: 'bolt',
      bloat: 'shield',
      drivers_sys: 'driver',
    };
    return ci(map[catId] || 'sparkle', extraClass);
  }

  window.ci = ci;
  window.hydrateIcons = hydrateIcons;
  window.capsuleIcon = capsuleIcon;
  window.quickHealthIcon = quickHealthIcon;
  window.CORE_ICONS = PATHS;
})();
