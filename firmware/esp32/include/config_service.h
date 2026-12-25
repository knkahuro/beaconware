#ifndef CONFIG_SERVICE_H
#define CONFIG_SERVICE_H

#include <Arduino.h>
#include <NimBLEDevice.h>

// Valid 128-bit hex UUIDs for the Beaconware GATT Configuration Service
// (cli/spec.md uses 0000beac-... as the readable prefix)
#define BW_SERVICE_UUID        "0000beac-0000-1000-8000-00805f9b34fb"
#define BW_CHAR_WRITE_CFG_UUID "0000beac-0001-1000-8000-00805f9b34fb"
#define BW_CHAR_TELEMETRY_UUID "0000beac-0002-1000-8000-00805f9b34fb"
#define BW_CHAR_DEV_INFO_UUID  "0000beac-0005-1000-8000-00805f9b34fb"

// Boot/config button pin per hardware/esp32/boards.md (active-low)
#define CONFIG_BUTTON_PIN 0
#define CONFIG_WINDOW_MS  60000UL

#define FW_VERSION "Beacon 1.0"
#define HW_REVISION "esp32c3"

/**
 * Persistent beacon configuration stored in NVS (Preferences).
 */
struct BeaconConfig {
  uint8_t uuid[16];
  uint16_t major;
  uint16_t minor;
  int8_t tx_power;
  uint16_t adv_interval_ms;
  uint16_t sleep_sec;
};

/** Load config from NVS, create GATT service, and register config characteristics. */
NimBLEService* config_service_init(NimBLEServer* server);

/** Handle button input, config window timeout, and telemetry notifications. */
void config_service_loop();

/** Return true while the device is in connectable configuration mode. */
bool config_service_is_window_open();

/** Return true if a BLE GATT client is currently connected. */
bool config_service_client_connected();

/** Extend or open the 60-second connectable configuration window. */
void config_service_open_window();

/** Access the current in-memory beacon configuration. */
const BeaconConfig& config_service_get();

#endif
