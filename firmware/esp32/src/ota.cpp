#include "ota.h"
#include <Update.h>

// Simple 1-byte ota_control opcodes
#define OTA_CMD_BEGIN 0x01
#define OTA_CMD_END   0x02
#define OTA_CMD_ABORT 0x03

static bool updating = false;
static bool reboot_pending = false;

class OtaControlCallback : public NimBLECharacteristicCallbacks {
  void onWrite(NimBLECharacteristic* c) override {
    std::string val = c->getValue();
    if (val.empty()) return;

    uint8_t cmd = (uint8_t)val[0];
    if (cmd == OTA_CMD_BEGIN) {
      if (Update.begin(UPDATE_SIZE_UNKNOWN)) {
        updating = true;
      }
    } else if (cmd == OTA_CMD_END && updating) {
      if (Update.end(true)) {
        updating = false;
        reboot_pending = true;
      } else {
        Update.abort();
        updating = false;
      }
    } else if (cmd == OTA_CMD_ABORT && updating) {
      Update.abort();
      updating = false;
    }
  }
};

class OtaDataCallback : public NimBLECharacteristicCallbacks {
  void onWrite(NimBLECharacteristic* c) override {
    if (!updating) return;
    std::string val = c->getValue();
    if (!val.empty()) {
      Update.write(reinterpret_cast<const uint8_t*>(val.data()), val.size());
    }
  }
};

void ota_init(NimBLEService* service) {
  NimBLECharacteristic* ctrl = service->createCharacteristic(
    BW_CHAR_OTA_CTRL_UUID, NIMBLE_PROPERTY::WRITE
  );
  ctrl->setCallbacks(new OtaControlCallback());

  NimBLECharacteristic* data = service->createCharacteristic(
    BW_CHAR_OTA_DATA_UUID, NIMBLE_PROPERTY::WRITE | NIMBLE_PROPERTY::WRITE_NR
  );
  data->setCallbacks(new OtaDataCallback());
}

void ota_loop() {
  if (reboot_pending) {
    delay(200);
    ESP.restart();
  }
}

bool ota_in_progress() {
  return updating;
}
