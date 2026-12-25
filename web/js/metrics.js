/**
 * Metrics view controller for Beaconware dashboard.
 * Consumes GET /v1/metrics and GET /v1/beacons.
 */

async function loadMetrics() {
  const since = document.getElementById('metric-since').value.trim();
  const until = document.getElementById('metric-until').value.trim();
  const params = new URLSearchParams();
  if (since) params.set('since', since);
  if (until) params.set('until', until);
  const query = params.toString() ? `?${params.toString()}` : '';

  try {
    const m = await apiFetch(`/metrics${query}`);
    renderMetrics(m);
    setApiStatus('api-status', true);
  } catch {
    const container = document.getElementById('metrics-cards');
    container.textContent = '';
    const p = document.createElement('p');
    p.style.color = '#e74c3c';
    p.textContent = 'Metrics unavailable';
    container.appendChild(p);
    setApiStatus('api-status', false);
  }
}

async function loadPerDeviceMetrics() {
  try {
    const data = await apiFetch('/beacons?limit=100');
    renderPerDeviceTable(data.beacons || []);
  } catch {
    const tbody = document.getElementById('metric-rows');
    tbody.textContent = '';
    const tr = document.createElement('tr');
    const td = document.createElement('td');
    td.colSpan = 5;
    td.style.color = '#e74c3c';
    td.textContent = 'Data unavailable';
    tr.appendChild(td);
    tbody.appendChild(tr);
  }
}

function createMetricCard(title, value, sub) {
  const card = document.createElement('div');
  card.className = 'bw-metric-card';

  const h3 = document.createElement('h3');
  h3.textContent = title;

  const valEl = document.createElement('div');
  valEl.className = 'value';
  valEl.textContent = value;

  const subEl = document.createElement('div');
  subEl.className = 'sub';
  subEl.textContent = sub;

  card.append(h3, valEl, subEl);
  return card;
}

function renderMetrics(m) {
  const container = document.getElementById('metrics-cards');
  container.textContent = '';

  container.append(
    createMetricCard(
      'Devices',
      String(m.beacons?.total ?? '-'),
      `${m.beacons?.active ?? '-'} active, ${m.beacons?.offline ?? '-'} offline`
    ),
    createMetricCard(
      'Temperature',
      `${m.temperature?.avg ?? '-'}°C`,
      `${m.temperature?.min ?? '-'} / ${m.temperature?.max ?? '-'}°C`
    ),
    createMetricCard(
      'Motion',
      String(m.motion?.event_count ?? '-'),
      'events'
    ),
    createMetricCard(
      'Battery',
      `${m.battery?.avg ?? '-'}%`,
      `${m.battery?.low_count ?? '-'} low`
    ),
    createMetricCard(
      'Sightings',
      String(m.sightings?.count ?? '-'),
      `${m.sightings?.per_hour ?? '-'}/hr`
    )
  );
}

/**
 * Safely render per-device metrics rows using textContent.
 * @param {Array<Object>} devices
 */
function renderPerDeviceTable(devices) {
  const tbody = document.getElementById('metric-rows');
  tbody.textContent = '';
  devices.forEach(d => {
    const tr = document.createElement('tr');
    const cells = [
      d.uuid ?? '-',
      d.temperature != null ? `${d.temperature}°C` : '-',
      d.motion_events ?? '-',
      d.battery != null ? `${d.battery}%` : '-',
      d.last_rssi != null ? `${d.last_rssi} dBm` : '-'
    ];
    cells.forEach(text => {
      const td = document.createElement('td');
      td.textContent = text;
      tr.appendChild(td);
    });
    tbody.appendChild(tr);
  });
}

document.getElementById('refresh-metrics').addEventListener('click', () => {
  loadMetrics();
  loadPerDeviceMetrics();
});

loadMetrics();
loadPerDeviceMetrics();
