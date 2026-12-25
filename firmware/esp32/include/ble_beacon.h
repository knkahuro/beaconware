#ifndef BLE_BEACON_H
#define BLE_BEACON_H

#include <Arduino.h>
#include <NimBLEDevice.h>

// Standard Apple iBeacon Manufacturer Specific Data: 25 bytes
// (2-byte Company ID 0x004C + 0x02 + 0x15 + 16-byte UUID + 2 Major + 2 Minor + 1 TX power)
#define BW_IBEACON_MSD_LEN 25

// Beacon 2.0 / GATT Telemetry Manufacturer Specific Data: 11 bytes
// (2-byte Company ID 0xFFFF + 0x01 + Battery + Humidity + Temp16 + Motion16 + Seq16)
#define BW_TELEMETRY_MSD_LEN 11
#define BW_COMPANY_ID_LSB 0xFF
#define BW_COMPANY_ID_MSB 0xFF
#define BW_FRAME_TYPE_TELEMETRY 0x01

/**
 * Initialize NimBLE, create the GATT server, and return it so services can attach.
 */
NimBLEServer* ble_beacon_init();

/**
 * Build the standard 25-byte Apple iBeacon MSD frame (Beacon 1.0) and update
 * BLE advertising (ADV_IND during config window, ADV_NONCONN_IND otherwise).
 */
void ble_beacon_update(bool connectable);

/**
 * Build the 25-byte standard Apple iBeacon MSD into `out_buf`.
 */
void ble_beacon_build_ibeacon(uint8_t* out_buf);

/**
 * Build the 11-byte Beaconware telemetry MSD into `out_buf` (for GATT / Beacon 2.0 SCAN_RSP).
 */
void ble_beacon_build_telemetry(uint8_t* out_buf);

/** Return and increment the RTC-persisted sequence number. */
uint16_t ble_beacon_sequence();
void ble_beacon_next_sequence();

#endif
