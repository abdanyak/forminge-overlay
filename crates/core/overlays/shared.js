/* Shared lightweight WebSocket, theme engine, & styling helpers for Forminge Overlay browser sources */
(function () {
  const THEMES = {
    'flork-mono': {
      id: 'flork-mono',
      bg: '#ffffff',
      text: '#111111',
      muted: 'rgba(17, 17, 17, 0.68)',
      accent: '#111111',
      accent2: '#3f3f46',
      border: '#111111',
      shadow: '5px 5px 0px #111111',
      pillBg: '#f4f4f5',
      trackBg: '#ffffff',
      radius: 10,
      font: "'Plus Jakarta Sans', 'Segoe UI', 'Trebuchet MS', system-ui, sans-serif",
      barGradient: 'repeating-linear-gradient(-45deg, #111111 0 8px, #3f3f46 8px 16px)',
      badgeBg: '#111111',
      badgeColor: '#ffffff',
      backdrop: 'none',
      borderWidth: '2.5px',
    },
    'neon-cyber': {
      id: 'neon-cyber',
      bg: '#070b18',
      text: '#e0f2fe',
      muted: 'rgba(125, 211, 252, 0.78)',
      accent: '#22d3ee',
      accent2: '#e879f9',
      border: 'rgba(34, 211, 238, 0.72)',
      shadow: '0 0 18px rgba(34, 211, 238, 0.24), 0 10px 26px rgba(2, 6, 23, 0.72)',
      pillBg: 'rgba(34, 211, 238, 0.14)',
      trackBg: 'rgba(15, 23, 42, 0.9)',
      radius: 0,
      font: "'JetBrains Mono', 'Cascadia Code', 'Consolas', monospace",
      barGradient: 'repeating-linear-gradient(90deg, #22d3ee 0 10px, rgba(7, 11, 24, 0.92) 10px 13px)',
      badgeBg: 'linear-gradient(135deg, #06b6d4, #e879f9)',
      badgeColor: '#050814',
      backdrop: 'none',
      borderWidth: '1.5px',
    },
    'pastel-anime': {
      id: 'pastel-anime',
      bg: '#fff4f8',
      text: '#581c59',
      muted: 'rgba(134, 59, 136, 0.75)',
      accent: '#ec4899',
      accent2: '#a855f7',
      border: '#f9a8d4',
      shadow: '0 8px 20px rgba(236, 72, 153, 0.18)',
      pillBg: '#fce7f3',
      trackBg: '#fce7f3',
      radius: 26,
      font: "'Nunito', 'Plus Jakarta Sans', 'Segoe UI', system-ui, sans-serif",
      barGradient: 'linear-gradient(90deg, #f472b6 0%, #c084fc 52%, #93c5fd 100%)',
      badgeBg: 'linear-gradient(135deg, #fb7185, #c084fc)',
      badgeColor: '#ffffff',
      backdrop: 'none',
      borderWidth: '2px',
    },
    'manga-shonen': {
      id: 'manga-shonen',
      bg: '#fafafa',
      text: '#0a0a0a',
      muted: 'rgba(10, 10, 10, 0.72)',
      accent: '#dc2626',
      accent2: '#facc15',
      border: '#0a0a0a',
      shadow: '5px 5px 0px #dc2626',
      pillBg: '#fef08a',
      trackBg: '#0a0a0a',
      radius: 2,
      font: "'Bahnschrift', 'Plus Jakarta Sans', 'Segoe UI', system-ui, sans-serif",
      barGradient: 'repeating-linear-gradient(-55deg, #dc2626 0 10px, #f59e0b 10px 18px)',
      badgeBg: '#dc2626',
      badgeColor: '#ffffff',
      backdrop: 'none',
      borderWidth: '3px',
    },
    'eva-mecha': {
      id: 'eva-mecha',
      bg: '#110a1f',
      text: '#f5f3ff',
      muted: 'rgba(196, 181, 253, 0.78)',
      accent: '#f97316',
      accent2: '#84cc16',
      border: '#84cc16',
      shadow: '0 0 16px rgba(168, 85, 247, 0.3), 0 8px 22px rgba(0, 0, 0, 0.72)',
      pillBg: 'rgba(249, 115, 22, 0.18)',
      trackBg: '#090612',
      radius: 0,
      font: "'JetBrains Mono', 'Cascadia Code', 'Consolas', monospace",
      barGradient: 'repeating-linear-gradient(-45deg, #f97316 0 9px, #84cc16 9px 14px, #0b0714 14px 17px)',
      badgeBg: '#f97316',
      badgeColor: '#0b0714',
      backdrop: 'none',
      borderWidth: '2px',
    },
    'ghibli-botanical': {
      id: 'ghibli-botanical',
      bg: '#fbf6ec',
      text: '#2f2419',
      muted: 'rgba(74, 59, 44, 0.74)',
      accent: '#3f6a4f',
      accent2: '#b08946',
      border: '#5f7f67',
      shadow: '0 8px 20px rgba(63, 106, 79, 0.16)',
      pillBg: '#eef3ec',
      trackBg: '#efe5d2',
      radius: 14,
      font: "'Palatino Linotype', 'Georgia', 'Plus Jakarta Sans', serif",
      barGradient: 'linear-gradient(90deg, #3f6a4f 0%, #6b9a72 58%, #c9a86a 100%)',
      badgeBg: '#8f3a35',
      badgeColor: '#fbf6ec',
      backdrop: 'none',
      borderWidth: '2px',
    },
    'bc-asta': {
      id: 'bc-asta',
      bg: '#141114',
      text: '#f5f5f4',
      muted: 'rgba(245, 245, 244, 0.76)',
      accent: '#ef4444',
      accent2: '#7f1d1d',
      border: '#dc2626',
      shadow: '0 0 16px rgba(220, 38, 38, 0.32), 0 8px 22px rgba(0, 0, 0, 0.78)',
      pillBg: 'rgba(220, 38, 38, 0.22)',
      trackBg: '#090708',
      radius: 0,
      font: "'Plus Jakarta Sans', 'Bahnschrift', 'Segoe UI', system-ui, sans-serif",
      barGradient: 'repeating-linear-gradient(-60deg, #dc2626 0 10px, #7f1d1d 10px 15px, #141114 15px 19px)',
      badgeBg: '#dc2626',
      badgeColor: '#ffffff',
      backdrop: 'none',
      borderWidth: '2px',
    },
    'bc-yuno': {
      id: 'bc-yuno',
      bg: '#f2fbf7',
      text: '#0f3d32',
      muted: 'rgba(15, 61, 50, 0.74)',
      accent: '#059669',
      accent2: '#d4af37',
      border: '#10b981',
      shadow: '0 8px 20px rgba(16, 185, 129, 0.2), 0 0 0 1px rgba(212, 175, 55, 0.4)',
      pillBg: '#e6f7ef',
      trackBg: '#d8f3e6',
      radius: 12,
      font: "'Plus Jakarta Sans', 'Segoe UI', 'Trebuchet MS', system-ui, sans-serif",
      barGradient: 'linear-gradient(90deg, #059669 0%, #34d399 55%, #d4af37 100%)',
      badgeBg: 'linear-gradient(135deg, #10b981, #d4af37)',
      badgeColor: '#ffffff',
      backdrop: 'none',
      borderWidth: '2px',
    },
    'bc-yami': {
      id: 'bc-yami',
      bg: '#08050f',
      text: '#f8f5ff',
      muted: 'rgba(216, 180, 254, 0.78)',
      accent: '#eab308',
      accent2: '#9333ea',
      border: '#eab308',
      shadow: '0 0 18px rgba(147, 51, 234, 0.36), 0 8px 24px rgba(0, 0, 0, 0.85)',
      pillBg: 'rgba(147, 51, 234, 0.24)',
      trackBg: '#030206',
      radius: 2,
      font: "'Plus Jakarta Sans', 'Segoe UI', 'Trebuchet MS', system-ui, sans-serif",
      barGradient: 'linear-gradient(90deg, #581c87 0%, #a855f7 52%, #eab308 100%)',
      badgeBg: '#1c122d',
      badgeColor: '#eab308',
      backdrop: 'none',
      borderWidth: '2px',
    },
    'transparent-minimal': {
      id: 'transparent-minimal',
      bg: 'transparent',
      text: '#ffffff',
      muted: 'rgba(255, 255, 255, 0.88)',
      accent: '#f5c84b',
      accent2: '#fde047',
      border: 'transparent',
      shadow: 'none',
      pillBg: 'transparent',
      trackBg: 'rgba(0, 0, 0, 0.48)',
      radius: 0,
      font: "'Plus Jakarta Sans', 'Segoe UI', system-ui, sans-serif",
      barGradient: 'linear-gradient(90deg, #f59e0b 0%, #fde047 100%)',
      badgeBg: 'transparent',
      badgeColor: '#f5c84b',
      backdrop: 'none',
      borderWidth: '0px',
    },
  };

  function hexToRgba(hex, alpha) {
    if (!hex || String(hex).trim().toLowerCase() === 'transparent') {
      return 'transparent';
    }
    const clean = (hex || '#111419').replace('#', '').trim();
    let r = 17, g = 20, b = 25;
    if (clean.length === 3) {
      r = parseInt(clean[0] + clean[0], 16);
      g = parseInt(clean[1] + clean[1], 16);
      b = parseInt(clean[2] + clean[2], 16);
    } else if (clean.length >= 6) {
      r = parseInt(clean.slice(0, 2), 16);
      g = parseInt(clean.slice(2, 4), 16);
      b = parseInt(clean.slice(4, 6), 16);
    }
    const a = typeof alpha === 'number' ? Math.max(0, Math.min(1, alpha)) : 0.9;
    if (Number.isNaN(r) || Number.isNaN(g) || Number.isNaN(b)) {
      return `rgba(17, 20, 25, ${a})`;
    }
    return `rgba(${r}, ${g}, ${b}, ${a})`;
  }

  function formatNumber(n) {
    const num = Number(n || 0);
    try {
      return num.toLocaleString('en-US');
    } catch {
      return String(num);
    }
  }

  function resolveTheme(config, widgetKey) {
    const qTheme = new URLSearchParams(window.location.search).get('theme');
    if (qTheme && THEMES[qTheme]) return THEMES[qTheme];
    const tcfg = (config && config.themes) || {};
    const override = widgetKey ? tcfg[widgetKey] : 'inherit';
    const picked = override && override !== 'inherit' ? override : tcfg.global;
    return THEMES[picked] || THEMES['flork-mono'];
  }

  function applyThemeVars(theme) {
    const t = typeof theme === 'string' ? (THEMES[theme] || THEMES['flork-mono']) : (theme || THEMES['flork-mono']);
    const root = document.documentElement;
    root.dataset.theme = t.id;
    root.style.setProperty('--fm-bg', t.bg);
    root.style.setProperty('--fm-text', t.text);
    root.style.setProperty('--fm-muted', t.muted);
    root.style.setProperty('--fm-accent', t.accent);
    root.style.setProperty('--fm-accent2', t.accent2);
    root.style.setProperty('--fm-border', t.border);
    root.style.setProperty('--fm-shadow', t.shadow);
    root.style.setProperty('--fm-pill-bg', t.pillBg);
    root.style.setProperty('--fm-track-bg', t.trackBg);
    root.style.setProperty('--fm-radius', t.radius + 'px');
    root.style.setProperty('--fm-font', t.font);
    root.style.setProperty('--fm-bar-grad', t.barGradient);
    root.style.setProperty('--fm-badge-bg', t.badgeBg);
    root.style.setProperty('--fm-badge-color', t.badgeColor);
    root.style.setProperty('--fm-backdrop', t.backdrop);
    root.style.setProperty('--fm-border-w', t.borderWidth);
    return t;
  }

  function connectFormingeWS(handlers) {
    let ws = null;
    let retryMs = 800;
    let closedByUser = false;

    function open() {
      if (closedByUser) return;
      const proto = location.protocol === 'https:' ? 'wss:' : 'ws:';
      const url = `${proto}//${location.host}/ws`;
      try {
        ws = new WebSocket(url);
      } catch {
        schedule();
        return;
      }

      ws.addEventListener('open', () => {
        retryMs = 800;
        if (handlers.onOpen) handlers.onOpen();
      });

      ws.addEventListener('message', (ev) => {
        let msg;
        try {
          msg = JSON.parse(ev.data);
        } catch {
          return;
        }
        if (msg && msg.type && handlers.onMessage) {
          handlers.onMessage(msg.type, msg.data);
        }
      });

      ws.addEventListener('close', () => {
        if (handlers.onClose) handlers.onClose();
        schedule();
      });

      ws.addEventListener('error', () => {
        try { ws.close(); } catch {}
      });
    }

    function schedule() {
      if (closedByUser) return;
      setTimeout(open, retryMs);
      retryMs = Math.min(retryMs * 1.6, 8000);
    }

    if (new URLSearchParams(window.location.search).get('preview') === '1') {
      return () => {};
    }

    open();
    return () => {
      closedByUser = true;
      if (ws) try { ws.close(); } catch {}
    };
  }

  function isDarkHex(hex) {
    const clean = String(hex || '#ffffff').replace('#', '').trim();
    if (clean.length < 3) return false;
    let r = 255, g = 255, b = 255;
    if (clean.length === 3) {
      r = parseInt(clean[0] + clean[0], 16);
      g = parseInt(clean[1] + clean[1], 16);
      b = parseInt(clean[2] + clean[2], 16);
    } else if (clean.length >= 6) {
      r = parseInt(clean.slice(0, 2), 16);
      g = parseInt(clean.slice(2, 4), 16);
      b = parseInt(clean.slice(4, 6), 16);
    }
    return (r * 299 + g * 587 + b * 114) / 1000 < 140;
  }

  function resolveColor(userHex, themeHex, legacyFlorkHex, themeId) {
    const u = String(userHex || '').trim().toLowerCase();
    const t = String(themeHex || '').trim().toLowerCase();
    const l = String(legacyFlorkHex || '').trim().toLowerCase();
    if (!/^#[0-9a-f]{3}([0-9a-f]{3})?$/.test(u)) {
      return { hex: themeHex, custom: false };
    }
    // Preserve non-Flork theme defaults on legacy configs that still hold Flork's #ffffff/#111111
    if (themeId !== 'flork-mono' && u === l && u !== t) {
      return { hex: themeHex, custom: false };
    }
    return { hex: u, custom: u !== t };
  }

  // Apply explicit ?theme= query param synchronously before WS connects (prevents FOUC/fallback)
  const initialParams = new URLSearchParams(window.location.search);
  const initialTheme = initialParams.get('theme');
  if (initialTheme && THEMES[initialTheme]) {
    applyThemeVars(THEMES[initialTheme]);
  }

  // Crisp vector scaling inside /overlay/all iframes (avoids blurry Chromium GPU transform:scale bitmaps)
  function applyOverlayScale(raw) {
    const z = Number(raw);
    if (!Number.isFinite(z) || z <= 0) return;
    const safe = Math.max(0.1, Math.min(4, z));
    document.documentElement.style.zoom = Math.abs(safe - 1) < 0.002 ? '' : String(safe);
  }
  const initialZoom = initialParams.get('zoom');
  if (initialZoom) applyOverlayScale(initialZoom);
  window.addEventListener('message', (ev) => {
    const d = ev.data;
    if (d && d.source === 'forminge-parent' && d.type === 'set-scale') {
      applyOverlayScale(d.scale);
    }
  });

  window.Forminge = {
    THEMES,
    hexToRgba,
    isDarkHex,
    resolveColor,
    formatNumber,
    resolveTheme,
    applyThemeVars,
    applyOverlayScale,
    connectWS: connectFormingeWS,
  };
})();
