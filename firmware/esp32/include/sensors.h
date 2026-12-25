#ifndef SENSORS_H
#define SENSORS_H

#include <Arduino.h>

// Default I2C pins per hardware/esp32/boards.md (ESP32-C3 SuperMini)
// Uses GPIO 6/7 to avoid conflicting with onboard BOOT button on GPIO 9
#define I2C_SDA_PIN 6
#define I2C_SCL_PIN 7

// Sentinel values matching docs/api/ble-frame.md
#define TEMP_UNKNOWN     ((int16_t)0x8000)
#define HUMIDITY_UNKNOWN 0xFF
#define BATTERY_UNKNOWN  0xFF

/**
 * Snapshot of on-board sensor telemetry.
 */
struct TelemetryData {
  int16_t temperature_x100;
  uint8_t humidity_pct;
  uint8_t battery_pct;
  uint16_t motion_counter;
};

/** Initialize I2C bus and probe optional temperature/humidity and motion sensors. */
void sensors_init();

/** Poll connected sensors and update the cached telemetry snapshot. */
void sensors_poll();

/** Return the latest telemetry snapshot. */
TelemetryData sensors_get_telemetry();

/** Increment the RTC-persisted motion counter (e.g., on accelerometer interrupt). */
void sensors_record_motion();

#endif
