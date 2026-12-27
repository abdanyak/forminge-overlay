/* Shared lightweight WebSocket, theme engine, & styling helpers for Forminge Overlay browser sources */
(function () {
  const THEMES = {
    'flork-mono': {
      id: 'flork-mono',
      bg: '#ffffff',
      text: '#111111',
      muted: 'rgba(17, 17, 17, 0.65)',
      accent: '#111111',
      accent2: '#3f3f46',
      border: 'rgba(24, 24, 27, 0.16)',
      shadow: '0 2px 6px rgba(0, 0, 0, 0.06), 0 16px 40px rgba(0, 0, 0, 0.16)',
      pillBg: 'rgba(17, 17, 17, 0.08)',
      trackBg: 'rgba(17, 17, 17, 0.14)',
      radius: 18,
      font: "'Plus Jakarta Sans', 'Inter', 'Segoe UI', system-ui, -apple-system, sans-serif",
      barGradient: 'linear-gradient(90deg, #111111, #3f3f46)',
      badgeBg: '#111111',
      badgeColor: '#ffffff',
      backdrop: 'none',
      borderWidth: '1.5px',
    },
    'neon-cyber': {
      id: 'neon-cyber',
      bg: '#0b1020',
      text: '#f0f9ff',
      muted: 'rgba(186, 230, 253, 0.72)',
      accent: '#22d3ee',
      accent2: '#e879f9',
      border: 'rgba(34, 211, 238, 0.58)',
      shadow: '0 0 0 1px rgba(232, 121, 249, 0.25), 0 0 28px rgba(34, 211, 238, 0.28), 0 14px 36px rgba(2, 6, 23, 0.75)',
      pillBg: 'rgba(34, 211, 238, 0.14)',
      trackBg: 'rgba(148, 163, 184, 0.24)',
      radius: 8,
      font: "'JetBrains Mono', 'Rajdhani', 'Segoe UI', system-ui, sans-serif",
      barGradient: 'linear-gradient(90deg, #06b6d4, #a855f7, #e879f9)',
      badgeBg: 'linear-gradient(135deg, #06b6d4, #e879f9)',
      badgeColor: '#050814',
      backdrop: 'blur(10px)',
      borderWidth: '1.5px',
    },
    'pastel-anime': {
      id: 'pastel-anime',
      bg: '#fff5f8',
      text: '#4a1d4f',
      muted: 'rgba(112, 54, 114, 0.68)',
      accent: '#ec4899',
      accent2: '#a855f7',
      border: 'rgba(244, 114, 182, 0.45)',
      shadow: '0 4px 10px rgba(236, 72, 153, 0.14), 0 16px 36px rgba(168, 85, 247, 0.18)',
      pillBg: 'rgba(236, 72, 153, 0.12)',
      trackBg: 'rgba(236, 72, 153, 0.16)',
      radius: 26,
      font: "'Nunito', 'Quicksand', 'Plus Jakarta Sans', 'Segoe UI', system-ui, sans-serif",
      barGradient: 'linear-gradient(90deg, #f472b6, #c084fc, #60a5fa)',
      badgeBg: 'linear-gradient(135deg, #f472b6, #a855f7)',
      badgeColor: '#ffffff',
      backdrop: 'none',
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
