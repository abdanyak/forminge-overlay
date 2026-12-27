/* Shared lightweight WebSocket & styling helpers for Forminge Overlay browser sources */
(function () {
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
    hexToRgba,
    formatNumber,
    connectWS: connectFormingeWS,
  };
})();
