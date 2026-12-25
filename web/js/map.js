/**
 * Leaflet map view for Beaconware dashboard.
 * Loads initial positions from GET /v1/map and updates markers via WebSocket /v1/stream.
 */

let map;
let markers = {};

/** Initialize the Leaflet map with OpenStreetMap tiles. */
function initMap() {
  map = L.map('map', {
    center: [20.0, 0.0],
    zoom: 2
  });

  L.tileLayer('https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png', {
    attribution: '&copy; OpenStreetMap contributors'
  }).addTo(map);
}

/** Build popup text safely for a beacon marker. */
function buildPopupContent(b) {
  const container = document.createElement('div');
  const title = document.createElement('strong');
  title.textContent = b.uuid || b.beacon_uuid || '-';
  const rssiLine = document.createTextNode(`RSSI: ${b.rssi ?? '-'} dBm`);
  const tsLine = document.createTextNode(b.ts ?? '-');

  container.append(title, document.createElement('br'), rssiLine, document.createElement('br'), tsLine);
  return container;
}

/** Create or update a single beacon marker on the map. */
function upsertMarker(b) {
  if (!map) return;
  const lat = b.lat ?? b.gateway_lat;
  const lon = b.lon ?? b.gateway_lon;
  const uuid = b.uuid || b.beacon_uuid;
  if (lat == null || lon == null || !uuid) return;

  const key = `${uuid}-${b.major ?? 0}-${b.minor ?? 0}`;
  if (markers[key]) {
    markers[key].setLatLng([lat, lon]).setPopupContent(buildPopupContent(b));
  } else {
    markers[key] = L.marker([lat, lon])
      .bindPopup(buildPopupContent(b))
      .addTo(map);
  }
}

/**
 * Replace map markers with the latest beacon positions from GET /v1/map.
 * @param {Array<{uuid: string, major?: number, minor?: number, lat?: number, lon?: number, rssi?: number, ts?: string}>} beacons
 */
function updateMap(beacons) {
  if (!map) return;

  Object.values(markers).forEach(m => map.removeLayer(m));
  markers = {};

  beacons.forEach(upsertMarker);

  const markerList = Object.values(markers);
  if (markerList.length > 0) {
    const group = L.featureGroup(markerList);
    map.fitBounds(group.getBounds().pad(0.1));
  }
}

/** Fetch initial beacon positions and update the map and API status indicator. */
async function loadMap() {
  try {
    const data = await apiFetch('/map?limit=100');
    if (!map) initMap();
    updateMap(data.beacons || []);
    setApiStatus('api-status', true);
  } catch {
    setApiStatus('api-status', false);
  }
}

initMap();
loadMap();
connectStream(upsertMarker);
