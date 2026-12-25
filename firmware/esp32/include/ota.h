#ifndef OTA_H
#define OTA_H

#include <Arduino.h>
#include <NimBLEDevice.h>

#define BW_CHAR_OTA_CTRL_UUID "0000beac-0003-1000-8000-00805f9b34fb"
#define BW_CHAR_OTA_DATA_UUID "0000beac-0004-1000-8000-00805f9b34fb"

/** Attach OTA control and data characteristics to the Beaconware GATT service. */
void ota_init(NimBLEService* service);

/** Process pending OTA completion / reboot tasks. */
void ota_loop();

/** Return true while an OTA firmware transfer is in progress. */
bool ota_in_progress();

#endif
