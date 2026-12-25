#include <Arduino.h>
#include "ble_beacon.h"
#include "sensors.h"
#include "config_service.h"
#include "ota.h"

// Duration to broadcast non-connectable advertisements per wake cycle before sleeping
#define ADV_BURST_MS 1000UL

static unsigned long wake_started_at = 0;

void setup() {
  Serial.begin(115200);
  wake_started_at = millis();

  sensors_init();
  sensors_poll();

  NimBLEServer* server = ble_beacon_init();
  NimBLEService* service = config_service_init(server);
  ota_init(service);
  service->start();

  ble_beacon_update(config_service_is_window_open());
}

void loop() {
  sensors_poll();
  config_service_loop();
  ota_loop();

  bool connectable = config_service_is_window_open() ||
                     config_service_client_connected() ||
                     ota_in_progress();

  ble_beacon_update(connectable);

  // Enter deep sleep after ADV_BURST_MS when not in config/OTA mode and sleep_sec > 0
  uint16_t sleep_sec = config_service_get().sleep_sec;
  if (!connectable && sleep_sec > 0 && (millis() - wake_started_at >= ADV_BURST_MS)) {
    ble_beacon_next_sequence();
    NimBLEDevice::deinit(true);
    esp_deep_sleep_enable_gpio_wakeup(1ULL << CONFIG_BUTTON_PIN, ESP_GPIO_WAKEUP_GPIO_LOW);
    esp_sleep_enable_timer_wakeup((uint64_t)sleep_sec * 1000000ULL);
    esp_deep_sleep_start();
  }

  delay(50);
}
