#include "ble_beacon.h"
#include "config_service.h"
#include "sensors.h"

// Persist sequence number across deep sleep; wraps at 0xFFFF.
RTC_DATA_ATTR static uint16_t rtc_sequence_num = 0;

static NimBLEServer* ble_server = nullptr;
static bool last_connectable_mode = false;
static bool adv_started = false;

NimBLEServer* ble_beacon_init() {
  NimBLEDevice::init("Beaconware");
  NimBLEDevice::setPower(ESP_PWR_LVL_P3);
  ble_server = NimBLEDevice::createServer();
  return ble_server;
}

void ble_beacon_build_ibeacon(uint8_t* out_buf) {
  const BeaconConfig& cfg = config_service_get();

  // Offset 0..1: Apple Company ID (0x004C little-endian)
  out_buf[0] = 0x4C;
  out_buf[1] = 0x00;
  // Offset 2..3: iBeacon type (0x02) and data length (0x15 = 21 bytes)
  out_buf[2] = 0x02;
  out_buf[3] = 0x15;
  // Offset 4..19: 128-bit UUID
  memcpy(&out_buf[4], cfg.uuid, 16);
  // Offset 20..21: Major (network byte order / big-endian)
  out_buf[20] = (uint8_t)(cfg.major >> 8);
  out_buf[21] = (uint8_t)(cfg.major & 0xFF);
  // Offset 22..23: Minor (network byte order / big-endian)
  out_buf[22] = (uint8_t)(cfg.minor >> 8);
  out_buf[23] = (uint8_t)(cfg.minor & 0xFF);
  // Offset 24: Calibrated TX power (signed int8 dBm at 1m)
  out_buf[24] = (uint8_t)cfg.tx_power;
}

void ble_beacon_build_telemetry(uint8_t* out_buf) {
  TelemetryData t = sensors_get_telemetry();

  // Offset 0..1: Company ID (0xFFFF little-endian)
  out_buf[0] = BW_COMPANY_ID_LSB;
  out_buf[1] = BW_COMPANY_ID_MSB;
  // Offset 2: Frame type (0x01 = Beaconware telemetry)
  out_buf[2] = BW_FRAME_TYPE_TELEMETRY;
  // Offset 3..4: Battery & Humidity
  out_buf[3] = t.battery_pct;
  out_buf[4] = t.humidity_pct;
  // Offset 5..6: Temperature (°C * 100, signed int16 little-endian)
  out_buf[5] = (uint8_t)(t.temperature_x100 & 0xFF);
  out_buf[6] = (uint8_t)((t.temperature_x100 >> 8) & 0xFF);
  // Offset 7..8: Motion counter (uint16 little-endian)
  out_buf[7] = (uint8_t)(t.motion_counter & 0xFF);
  out_buf[8] = (uint8_t)((t.motion_counter >> 8) & 0xFF);
  // Offset 9..10: Sequence number (uint16 little-endian)
  out_buf[9] = (uint8_t)(rtc_sequence_num & 0xFF);
  out_buf[10] = (uint8_t)((rtc_sequence_num >> 8) & 0xFF);
}

void ble_beacon_update(bool connectable) {
  const BeaconConfig& cfg = config_service_get();
  NimBLEAdvertising* adv = NimBLEDevice::getAdvertising();

  uint8_t msd[BW_IBEACON_MSD_LEN];
  ble_beacon_build_ibeacon(msd);

  NimBLEAdvertisementData adv_data;
  adv_data.setFlags(BLE_HS_ADV_F_DISC_GEN | BLE_HS_ADV_F_BREDR_UNSUP);
  adv_data.setManufacturerData(std::string(reinterpret_cast<char*>(msd), BW_IBEACON_MSD_LEN));

  if (adv_started && last_connectable_mode != connectable) {
    adv->stop();
    adv_started = false;
  }

  // Convert ms to 0.625 ms BLE advertising units
  uint16_t units = (uint16_t)constrain((cfg.adv_interval_ms * 1000UL) / 625UL, 32, 16000);
  adv->setMinInterval(units);
  adv->setMaxInterval(units);
  adv->setAdvertisementData(adv_data);

  if (connectable) {
    adv->setAdvertisementType(BLE_GAP_CONN_MODE_UND);
    NimBLEAdvertisementData scan_rsp;
    scan_rsp.setName("Beaconware");
    scan_rsp.setCompleteServices(NimBLEUUID(BW_SERVICE_UUID));
    adv->setScanResponseData(scan_rsp);
  } else {
    // Beacon 1.0: pure non-connectable standard iBeacon
    adv->setAdvertisementType(BLE_GAP_CONN_MODE_NON);
  }

  if (!adv_started) {
    adv->start();
    adv_started = true;
    last_connectable_mode = connectable;
  }
}

uint16_t ble_beacon_sequence() {
  return rtc_sequence_num;
}

void ble_beacon_next_sequence() {
  rtc_sequence_num++;
}
