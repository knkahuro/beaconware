# Breadboard & Perfboard Wiring — ESP32-C3 SuperMini

This guide matches the pin definitions in `firmware/esp32/include/sensors.h` and `firmware/esp32/include/config_service.h`.

## 1. Power & Decoupling

```text
  [Battery +] ──►|── (Schottky 1N5819/BAT54) ──┬──► 3V3 (ESP32-C3)
                                               │
                                             [===] 100–220 µF (bulk cap)
                                             [===] 0.1 µF (ceramic)
                                               │
  [Battery -] ─────────────────────────────────┴──► GND (ESP32-C3)
```

- **Important:** Always disconnect the battery or use the Schottky diode above before plugging in USB-C.
- **USB-powered beacons:** If powering solely via USB-C (`sleep_sec = 0` via `beacon config`), omit the battery, holder, and diode.

## 2. Config / Wake Button (Optional if using cold-boot window)

- Connect a tactile button between **`GPIO 0`** and **`GND`**.
- Firmware enables `INPUT_PULLUP` and `esp_deep_sleep_enable_gpio_wakeup` on `GPIO 0` (active-low). Pressing it wakes the beacon into a 60-second connectable configuration window.

## 3. I2C Sensors (Optional — Beacon 2.0 / GATT Telemetry)

| Sensor Pin | ESP32-C3 SuperMini Pin | Notes |
|------------|------------------------|-------|
| `VCC` / `VIN` | `3V3` | Do not feed 5V to 3.3V-only sensors |
| `GND` | `GND` | Common ground |
| `SDA` | `GPIO 6` | 4.7 kΩ pull-up (usually on breakout board) |
| `SCL` | `GPIO 7` | 4.7 kΩ pull-up (usually on breakout board) |

Supported I2C addresses in firmware:
- `0x70`: SHTC3 temperature & humidity sensor
- `0x40`: Si7021 temperature & humidity sensor
- `0x18` / `0x19`: LIS3DH accelerometer (planned)

If no I2C sensors are attached, the firmware automatically reports `0x8000` (temperature unknown) and `0xFF` (humidity unknown).

## 4. Battery Voltage Divider (Optional, for LiPo)

```text
  [LiPo + (max 4.2V)] ──[ 100 kΩ ]──┬──► GPIO 2 (ADC1_CH2)
                                    │
                                [ 100 kΩ ]
                                    │
                                   GND
```

- Halves the 3.0–4.2 V LiPo range to 1.5–2.1 V, safely within the ESP32-C3 ADC input range.
