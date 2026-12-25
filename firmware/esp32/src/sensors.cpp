#include "sensors.h"
#include <Wire.h>

// Persist motion counter across deep-sleep cycles; resets on cold power-on.
RTC_DATA_ATTR static uint16_t rtc_motion_counter = 0;

static TelemetryData current_telemetry = {
  TEMP_UNKNOWN,
  HUMIDITY_UNKNOWN,
  BATTERY_UNKNOWN,
  0
};

static bool has_shtc3 = false;
static bool has_si7021 = false;

/** Probe an I2C address to check whether a sensor responds with ACK. */
static bool i2c_probe(uint8_t addr) {
  Wire.beginTransmission(addr);
  return Wire.endTransmission() == 0;
}

/** Read temperature (°C * 100) and humidity (%) from an SHTC3 sensor at 0x70. */
static bool read_shtc3(int16_t& out_temp_x100, uint8_t& out_hum_pct) {
  // Wakeup command (0x3517)
  Wire.beginTransmission(0x70);
  Wire.write(0x35);
  Wire.write(0x17);
  if (Wire.endTransmission() != 0) return false;
  delay(1);

  // Measure T first, normal mode, clock stretching disabled (0x7866)
  Wire.beginTransmission(0x70);
  Wire.write(0x78);
  Wire.write(0x66);
  if (Wire.endTransmission() != 0) return false;
  delay(15);

  if (Wire.requestFrom(0x70, 6) != 6) return false;
  uint16_t raw_t = ((uint16_t)Wire.read() << 8) | Wire.read();
  Wire.read(); // CRC
  uint16_t raw_h = ((uint16_t)Wire.read() << 8) | Wire.read();
  Wire.read(); // CRC

  float temp_f = -45.0f + 175.0f * ((float)raw_t / 65535.0f);
  float hum_f = 100.0f * ((float)raw_h / 65535.0f);

  out_temp_x100 = (int16_t)roundf(temp_f * 100.0f);
  out_hum_pct = (uint8_t)constrain((int)roundf(hum_f), 0, 100);
  return true;
}

void sensors_init() {
  Wire.begin(I2C_SDA_PIN, I2C_SCL_PIN);
  has_shtc3 = i2c_probe(0x70);
  has_si7021 = i2c_probe(0x40);
  current_telemetry.motion_counter = rtc_motion_counter;
}

void sensors_poll() {
  current_telemetry.motion_counter = rtc_motion_counter;

  if (has_shtc3) {
    int16_t t = TEMP_UNKNOWN;
    uint8_t h = HUMIDITY_UNKNOWN;
    if (read_shtc3(t, h)) {
      current_telemetry.temperature_x100 = t;
      current_telemetry.humidity_pct = h;
    }
  } else if (!has_si7021) {
    current_telemetry.temperature_x100 = TEMP_UNKNOWN;
    current_telemetry.humidity_pct = HUMIDITY_UNKNOWN;
  }
}

TelemetryData sensors_get_telemetry() {
  return current_telemetry;
}

void sensors_record_motion() {
  rtc_motion_counter++;
  current_telemetry.motion_counter = rtc_motion_counter;
}
