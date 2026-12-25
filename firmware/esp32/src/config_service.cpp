#include "config_service.h"
#include "ble_beacon.h"
#include "sensors.h"
#include <ArduinoJson.h>
#include <Preferences.h>

static Preferences prefs;
static BeaconConfig active_config;
static NimBLECharacteristic* telemetry_char = nullptr;

static bool client_connected = false;
static bool window_open = false;
static unsigned long window_opened_at = 0;

// Default UUID matching docs/api/ble-frame.md example
static const uint8_t DEFAULT_UUID[16] = {
  0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
  0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, 0x00
};

/** Parse a 32-hex-char (with optional hyphens) UUID string into 16 bytes. */
static bool parse_uuid(const char* str, uint8_t* out_bytes) {
  uint8_t idx = 0;
  uint8_t hi = 0;
  bool have_hi = false;

  for (const char* p = str; *p && idx < 16; ++p) {
    if (*p == '-') continue;
    char c = *p;
    uint8_t val;
    if (c >= '0' && c <= '9') val = c - '0';
    else if (c >= 'a' && c <= 'f') val = 10 + (c - 'a');
    else if (c >= 'A' && c <= 'F') val = 10 + (c - 'A');
    else return false;

    if (!have_hi) {
      hi = val;
      have_hi = true;
    } else {
      out_bytes[idx++] = (hi << 4) | val;
      have_hi = false;
    }
  }
  return idx == 16 && !have_hi;
}

static void load_config() {
  prefs.begin("beaconware", true);
  if (prefs.getBytesLength("uuid") == 16) {
    prefs.getBytes("uuid", active_config.uuid, 16);
  } else {
    memcpy(active_config.uuid, DEFAULT_UUID, 16);
  }
  active_config.major = prefs.getUShort("major", 1);
  active_config.minor = prefs.getUShort("minor", 2);
  active_config.tx_power = prefs.getChar("tx_pwr", -56);
  active_config.adv_interval_ms = prefs.getUShort("adv_ms", 100);
  active_config.sleep_sec = prefs.getUShort("sleep_s", 30);
  prefs.end();
}

static void save_config() {
  prefs.begin("beaconware", false);
  prefs.putBytes("uuid", active_config.uuid, 16);
  prefs.putUShort("major", active_config.major);
  prefs.putUShort("minor", active_config.minor);
  prefs.putChar("tx_pwr", active_config.tx_power);
  prefs.putUShort("adv_ms", active_config.adv_interval_ms);
  prefs.putUShort("sleep_s", active_config.sleep_sec);
  prefs.end();
}

class ServerCallbacks : public NimBLEServerCallbacks {
  void onConnect(NimBLEServer* s) override {
    client_connected = true;
    config_service_open_window();
  }
  void onDisconnect(NimBLEServer* s) override {
    client_connected = false;
    window_opened_at = millis();
  }
};

class WriteConfigCallback : public NimBLECharacteristicCallbacks {
  void onWrite(NimBLECharacteristic* c) override {
    std::string val = c->getValue();
    StaticJsonDocument<256> doc;
    if (deserializeJson(doc, val) != DeserializationError::Ok) {
      return;
    }

    if (doc.containsKey("uuid")) {
      parse_uuid(doc["uuid"].as<const char*>(), active_config.uuid);
    }
    if (doc.containsKey("major")) {
      active_config.major = doc["major"].as<uint16_t>();
    }
    if (doc.containsKey("minor")) {
      active_config.minor = doc["minor"].as<uint16_t>();
    }
    if (doc.containsKey("adv_interval")) {
      active_config.adv_interval_ms = constrain(doc["adv_interval"].as<uint16_t>(), 100, 10000);
    }
    if (doc.containsKey("sleep_sec")) {
      active_config.sleep_sec = doc["sleep_sec"].as<uint16_t>();
    }

    save_config();
    config_service_open_window();
  }
};

NimBLEService* config_service_init(NimBLEServer* server) {
  load_config();
  pinMode(CONFIG_BUTTON_PIN, INPUT_PULLUP);

  // Open the 60s connectable config window on cold boot or button wake
  if (esp_sleep_get_wakeup_cause() != ESP_SLEEP_WAKEUP_TIMER) {
    config_service_open_window();
  }

  server->setCallbacks(new ServerCallbacks());
  NimBLEService* service = server->createService(BW_SERVICE_UUID);

  NimBLECharacteristic* write_cfg = service->createCharacteristic(
    BW_CHAR_WRITE_CFG_UUID, NIMBLE_PROPERTY::WRITE
  );
  write_cfg->setCallbacks(new WriteConfigCallback());

  telemetry_char = service->createCharacteristic(
    BW_CHAR_TELEMETRY_UUID, NIMBLE_PROPERTY::READ | NIMBLE_PROPERTY::NOTIFY
  );

  NimBLECharacteristic* dev_info = service->createCharacteristic(
    BW_CHAR_DEV_INFO_UUID, NIMBLE_PROPERTY::READ
  );
  StaticJsonDocument<128> info;
  info["fw"] = FW_VERSION;
  info["hw"] = HW_REVISION;
  info["battery"] = sensors_get_telemetry().battery_pct;
  String info_str;
  serializeJson(info, info_str);
  dev_info->setValue(info_str.c_str());

  return service;
}

void config_service_loop() {
  if (digitalRead(CONFIG_BUTTON_PIN) == LOW) {
    config_service_open_window();
  }

  if (window_open && !client_connected && (millis() - window_opened_at >= CONFIG_WINDOW_MS)) {
    window_open = false;
  }

  if (telemetry_char && client_connected) {
    uint8_t msd[BW_TELEMETRY_MSD_LEN];
    ble_beacon_build_telemetry(msd);
    telemetry_char->setValue(msd, BW_TELEMETRY_MSD_LEN);
  }
}

bool config_service_is_window_open() {
  return window_open;
}

bool config_service_client_connected() {
  return client_connected;
}

void config_service_open_window() {
  window_open = true;
  window_opened_at = millis();
}

const BeaconConfig& config_service_get() {
  return active_config;
}
