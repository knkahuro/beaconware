/**
 * Settings page controller: manages API base URL, API key, preferences, and local reset.
 */

const apiBaseInput = document.getElementById('api-base-input');
const apiBaseForm = document.getElementById('api-base-form');
const apiEndpointEl = document.getElementById('api-endpoint');
const apiKeyInput = document.getElementById('api-key');
const apiKeyForm = document.getElementById('api-key-form');
const prefsForm = document.getElementById('prefs-form');
const autoRefresh = document.getElementById('auto-refresh');
const notifications = document.getElementById('notifications');
const keySavedEl = document.getElementById('key-saved');

function loadState() {
  const savedBase = getApiBase();
  apiBaseInput.value = savedBase;
  apiEndpointEl.textContent = savedBase;

  const savedKey = localStorage.getItem('beaconware_api_key') || '';
  apiKeyInput.value = savedKey;
  keySavedEl.textContent = savedKey ? 'Yes' : 'No';
  autoRefresh.checked = localStorage.getItem('beaconware_autorefresh') === 'true';
  notifications.checked = localStorage.getItem('beaconware_notifications') === 'true';
}

async function checkApi() {
  try {
    await apiFetch('/beacons?limit=1');
    setApiStatus('api-status', true);
    setApiStatus('settings-api-status', true);
  } catch {
    setApiStatus('api-status', false);
    setApiStatus('settings-api-status', false);
  }
}

apiBaseForm.addEventListener('submit', (e) => {
  e.preventDefault();
  const base = apiBaseInput.value.trim().replace(/\/+$/, '');
  if (base) {
    localStorage.setItem('beaconware_api_base', base);
    apiEndpointEl.textContent = base;
    checkApi();
    toast('API endpoint saved');
  }
});

apiKeyForm.addEventListener('submit', (e) => {
  e.preventDefault();
  const key = apiKeyInput.value.trim();
  if (key) {
    localStorage.setItem('beaconware_api_key', key);
    keySavedEl.textContent = 'Yes';
    checkApi();
    toast('API key saved');
  }
});

prefsForm.addEventListener('submit', (e) => {
  e.preventDefault();
  localStorage.setItem('beaconware_autorefresh', autoRefresh.checked);
  localStorage.setItem('beaconware_notifications', notifications.checked);
  toast('Preferences saved');
});

document.getElementById('clear-data').addEventListener('click', () => {
  if (confirm('Clear saved API endpoint, API key and preferences?')) {
    localStorage.removeItem('beaconware_api_base');
    localStorage.removeItem('beaconware_api_key');
    localStorage.removeItem('beaconware_autorefresh');
    localStorage.removeItem('beaconware_notifications');
    loadState();
    checkApi();
    toast('Local data cleared');
  }
});

loadState();
checkApi();
