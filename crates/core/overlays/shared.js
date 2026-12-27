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
      font: "'Trebuchet MS', 'Plus Jakarta Sans', 'Segoe UI', system-ui, sans-serif",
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
      shadow: '0 0 22px rgba(34, 211, 238, 0.28), 0 12px 32px rgba(2, 6, 23, 0.8)',
      pillBg: 'rgba(34, 211, 238, 0.14)',
      trackBg: 'rgba(15, 23, 42, 0.9)',
      radius: 0,
      font: "'Cascadia Code', 'JetBrains Mono', 'Consolas', 'Courier New', monospace",
      barGradient: 'repeating-linear-gradient(90deg, #22d3ee 0 10px, rgba(7, 11, 24, 0.92) 10px 13px)',
      badgeBg: 'linear-gradient(135deg, #06b6d4, #e879f9)',
      badgeColor: '#050814',
      backdrop: 'blur(10px)',
      borderWidth: '1.5px',
    },
    'pastel-anime': {
      id: 'pastel-anime',
      bg: '#fff4f8',
      text: '#581c59',
      muted: 'rgba(134, 59, 136, 0.72)',
      accent: '#ec4899',
      accent2: '#a855f7',
      border: '#f9a8d4',
      shadow: '0 8px 24px rgba(236, 72, 153, 0.22), 0 2px 0 rgba(244, 114, 182, 0.35)',
      pillBg: '#fce7f3',
      trackBg: '#fce7f3',
      radius: 28,
      font: "'Nunito', 'Quicksand', 'Segoe UI', system-ui, sans-serif",
      barGradient: 'linear-gradient(90deg, #f472b6 0%, #c084fc 52%, #93c5fd 100%)',
      badgeBg: 'linear-gradient(135deg, #fb7185, #c084fc)',
      badgeColor: '#ffffff',
      backdrop: 'blur(8px)',
      borderWidth: '2px',
    },
  };

  function hexToRgba(hex, alpha) {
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

    open();
    return () => {
      closedByUser = true;
      if (ws) try { ws.close(); } catch {}
    };
  }

  window.Forminge = {
    THEMES,
    hexToRgba,
    formatNumber,
    resolveTheme,
    applyThemeVars,
    connectWS: connectFormingeWS,
  };
})();
