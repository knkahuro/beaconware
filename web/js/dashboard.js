/**
 * Device list controller for the Beaconware dashboard.
 * Loads initial beacons from GET /v1/beacons, supports client-side search,
 * and receives live updates over WebSocket /v1/stream.
 */

let allDevices = [];

/** Fetch registered beacons from the API and re-render the filtered table. */
async function loadDevices() {
  try {
    const data = await apiFetch('/beacons');
    allDevices = data.beacons || [];
    applySearchFilter();
    setApiStatus('api-status', true);
  } catch {
    setApiStatus('api-status', false);
  }
}

/** Merge a live WebSocket sighting into allDevices and refresh the view. */
function handleLiveSighting(sighting) {
  const uuid = sighting.beacon_uuid || sighting.uuid;
  if (!uuid) return;

  const existing = allDevices.find(d => d.uuid === uuid);
  if (existing) {
    if (sighting.rssi != null) existing.last_rssi = sighting.rssi;
    if (sighting.ts) existing.last_seen = sighting.ts;
    if (sighting.battery != null) existing.battery = sighting.battery;
    if (sighting.temperature != null) existing.temperature = sighting.temperature;
  } else {
    allDevices.unshift({
      uuid,
      major: sighting.major ?? 0,
      minor: sighting.minor ?? 0,
      last_rssi: sighting.rssi,
      battery: sighting.battery,
      temperature: sighting.temperature,
      last_seen: sighting.ts
    });
  }
  applySearchFilter();
}

/** Filter cached devices by the #search input value and render matching rows. */
function applySearchFilter() {
  const query = (document.getElementById('search')?.value || '').trim().toLowerCase();
  if (!query) {
    renderDevices(allDevices);
    return;
  }
  const filtered = allDevices.filter(d =>
    String(d.uuid || '').toLowerCase().includes(query) ||
    String(d.name || '').toLowerCase().includes(query) ||
    String(d.major ?? '').includes(query) ||
    String(d.minor ?? '').includes(query)
  );
  renderDevices(filtered);
}

/**
 * Render device rows into #device-rows.
 * @param {Array<Object>} devices
 */
function renderDevices(devices) {
  const tbody = document.getElementById('device-rows');
  tbody.innerHTML = '';
  devices.forEach(d => {
    const tr = document.createElement('tr');
    const tempSuffix = d.temperature != null ? ` (${d.temperature}°C)` : '';
    const cells = [
      d.uuid ?? '-',
      d.major ?? '-',
      d.minor ?? '-',
      d.last_rssi != null ? `${d.last_rssi} dBm` : '-',
      d.battery != null ? `${d.battery}%` : '-',
      `${d.last_seen ?? '-'}${tempSuffix}`
    ];
    cells.forEach(text => {
      const td = document.createElement('td');
      td.textContent = text;
      tr.appendChild(td);
    });
    tbody.appendChild(tr);
  });
}

document.getElementById('refresh').addEventListener('click', loadDevices);
document.getElementById('search').addEventListener('input', applySearchFilter);

loadDevices();
connectStream(handleLiveSighting);
