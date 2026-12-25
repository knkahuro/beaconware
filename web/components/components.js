/* ========================================
   Beaconware Dashboard — Shared JavaScript
   ======================================== */

const DEFAULT_API_BASE = 'http://localhost:8000/v1';

/** Return the configured API base URL (without trailing slash). */
function getApiBase() {
  return (localStorage.getItem('beaconware_api_base') || DEFAULT_API_BASE).replace(/\/+$/, '');
}

/** Return the saved Bearer API key from localStorage, or empty string. */
function apiKey() {
  return localStorage.getItem('beaconware_api_key') || '';
}

/** Build Authorization headers when an API key is present. */
function apiHeaders() {
  const key = apiKey();
  return key ? { 'Authorization': `Bearer ${key}` } : {};
}

/**
 * Perform a JSON request against the configured Beacon.io API.
 * @param {string} path - Endpoint path starting with '/'
 * @param {RequestInit} opts - Optional fetch options
 */
async function apiFetch(path, opts = {}) {
  const res = await fetch(`${getApiBase()}${path}`, {
    ...opts,
    headers: { ...apiHeaders(), ...(opts.headers || {}) }
  });
  if (!res.ok) throw new Error(`API ${res.status}`);
  return res.json();
}

/** Update an API status indicator element ('online' / 'offline'). */
function setApiStatus(elId, online) {
  const el = document.getElementById(elId);
  if (!el) return;
  el.textContent = online ? 'online' : 'offline';
  el.style.color = online ? '#2ecc71' : '#e74c3c';
}

/** Show a temporary toast notification in the bottom-right corner. */
function toast(message, type = 'info') {
  let el = document.getElementById('bw-toast');
  if (!el) {
    el = document.createElement('div');
    el.id = 'bw-toast';
    el.className = 'bw-toast';
    document.body.appendChild(el);
  }
  el.textContent = message;
  el.className = 'bw-toast show';
  setTimeout(() => { el.className = 'bw-toast'; }, 3000);
}

/**
 * Connect to WebSocket /v1/stream for real-time sighting events.
 * Automatically reconnects on disconnect.
 * @param {(sighting: Object) => void} onSighting
 * @returns {{ close: () => void }}
 */
function connectStream(onSighting) {
  let ws = null;
  let closedByCaller = false;
  let reconnectTimer = null;

  function open() {
    if (closedByCaller) return;
    const baseWs = getApiBase().replace(/^http/, 'ws');
    const key = apiKey();
    const url = key ? `${baseWs}/stream?token=${encodeURIComponent(key)}` : `${baseWs}/stream`;

    ws = new WebSocket(url);

    ws.onopen = () => {
      setApiStatus('api-status', true);
    };

    ws.onmessage = (event) => {
      try {
        const msg = JSON.parse(event.data);
        if (msg && msg.type === 'sighting' && msg.data) {
          onSighting(msg.data);
        }
      } catch {
        // Ignore malformed frames
      }
    };

    ws.onerror = () => {
      setApiStatus('api-status', false);
    };

    ws.onclose = () => {
      setApiStatus('api-status', false);
      if (!closedByCaller) {
        reconnectTimer = setTimeout(open, 5000);
      }
    };
  }

  open();

  return {
    close() {
      closedByCaller = true;
      if (reconnectTimer) clearTimeout(reconnectTimer);
      if (ws) ws.close();
    }
  };
}

/** Render plain-text rows into a table body by column keys. */
function renderTable(containerId, rows, columns) {
  const tbody = document.getElementById(containerId);
  if (!tbody) return;
  tbody.innerHTML = '';
  rows.forEach(row => {
    const tr = document.createElement('tr');
    columns.forEach(col => {
      const td = document.createElement('td');
      td.textContent = row[col] ?? '-';
      tr.appendChild(td);
    });
    tbody.appendChild(tr);
  });
}
