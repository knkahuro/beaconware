# ESP32 Boards for Beacon Prototyping

## Recommended board

**ESP32-C3 SuperMini**

- Form factor: ~18×35 mm, breadboard-friendly
- MCU: ESP32-C3 RISC-V single-core @ 160 MHz
- Radio: Wi-Fi 802.11 b/g/n + Bluetooth 5 (LE)
- Flash: 4 MB
- Power: 3.3 V regulator, USB-C, deep sleep ~5–45 µA (varies by clone LDO)
- Cost: $3–5

Why: smallest practical beacon PCB starting point, BLE 5.0 advertising extensions, lower active/sleep power than classic ESP32, cheap enough to deploy multiples for testing.

## Alternatives

| Board | Size | Best for | Trade-offs |
|-------|------|----------|------------|
| XIAO ESP32C3 | 21×17.5 mm | Embedded/final product | Castellated edges, built-in LiPo charger, harder to prototype bare |
| ESP32-C3 DevKitM-1 | 25×50 mm | Breadboard prototyping | Larger, less compact |
| ESP32 DevKit V1 | 55×27 mm | Learning only | Too large, higher power, classic ESP32 |
| ESP32-S3 | ~25×50 mm | Not recommended | More power, overkill for beacon |

## Recommended BOM (per beacon)

See [`bom.csv`](bom.csv) for a machine-readable parts list.

| Qty | Part | Notes |
|-----|------|-------|
| 1 | ESP32-C3 SuperMini | Main MCU |
| 1 | Battery (LiPo 3.7V + LDO, 2×AAA, or CR2032) | CR2032 requires bulk cap and aggressive duty cycling |
| 1 | Battery holder | CR2032 / AAA / JST-PH |
| 1 | 100–220 µF low-ESR capacitor | Bulk storage across 3V3/GND to prevent TX brown-outs |
| 1 | 0.1 µF ceramic decoupling cap | Near MCU 3V3/GND pins |
| 1 | Schottky diode (e.g. 1N5819 / BAT54) | Prevents USB-C 3.3V from back-feeding a non-rechargeable cell |
| 1 | Tactile push button | Config window / wake button on GPIO 0 (active-low) |
| 1 | SHTC3 or Si7021 breakout (optional) | Temperature & humidity, I2C |
| 1 | LIS3DH breakout (optional) | Motion detection, I2C |
| 2 | 100 kΩ resistors (optional) | Voltage divider for LiPo battery % sensing on GPIO 2 |
| 1 | Enclosure | 3D-printed, see `hardware/esp32/enclosure/` (planned) |

## Power notes

- **TX current spikes:** ESP32-C3 pulls 30–80 mA during wake and BLE TX. A bare CR2032 has high internal resistance and will brown-out without a **100–220 µF bulk capacitor** across `3V3`/`GND`.
- **Duty cycling:** Firmware defaults to 1 s broadcast burst every 30 s (`sleep_sec = 30`). For multi-month battery life, increase `sleep_sec` (e.g., 60–300 s) or use a LiPo/2×AAA pack.
- **USB-C safety:** Never connect USB-C while a non-rechargeable battery (such as a CR2032) is wired directly to `3V3` without a series Schottky diode.

## Pinout (SuperMini)

> **Note:** On many ESP32-C3 SuperMini boards, the onboard `BOOT` button is wired to `GPIO 9` (a strapping pin). I2C is placed on `GPIO 6 / 7` to avoid conflicting with `GPIO 9` at boot.

| Pin | Function | Notes |
|-----|----------|-------|
| GPIO 0 | Config / Wake button | Active-low, internal pull-up, RTC deep-sleep wake |
| GPIO 2 | Battery ADC (optional) | Midpoint of 100 kΩ / 100 kΩ divider (`ADC1_CH2`) |
| GPIO 6 | I2C SDA | SHTC3 / Si7021 / LIS3DH |
| GPIO 7 | I2C SCL | SHTC3 / Si7021 / LIS3DH |
| GPIO 8 | Onboard LED (many clones) | Avoid for I2C if using LED |
| GPIO 9 | Onboard BOOT button | Strapping pin — keep free |
| 3V3 / GND | Power rails | Add 100–220 µF + 0.1 µF caps |

Verify against your specific board revision before soldering. See [`wiring.md`](wiring.md) for connections.
