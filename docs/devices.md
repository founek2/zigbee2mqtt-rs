# Migrated devices

Devices whose zigbee-herdsman-converters definition is ported to a Rhai script in
[`devices/`](../devices/) (`devices/<brand>/<device>.rhai`). New ports follow the
[migrate-converter](../.claude/skills/migrate-converter/SKILL.md) skill.

| Device | State | Verified | Date |
| --- | :---: | --- | --- |
| Aqara [MCCGQ11LM](https://www.zigbee2mqtt.io/devices/MCCGQ11LM.html) — Door and window sensor | ✅ | no | 2026-11-27 |
| Aqara [SP-EUC01](https://www.zigbee2mqtt.io/devices/SP-EUC01.html) — Smart plug EU | 🟡 | no | 2026-11-27 |
| GiEX [QT06_2](https://www.zigbee2mqtt.io/devices/QT06_2.html) — Water irrigation valve | ✅ | no | 2026-11-27 |
| Lidl [HG08007](https://www.zigbee2mqtt.io/devices/HG08007.html) — Livarno Home outdoor LED band | ✅ | no | 2026-11-27 |
| Nous [DZ](https://www.zigbee2mqtt.io/devices/DZ.html) — DIN switch with power monitoring | ✅ | paired (Dongle-E) | 2026-11-27 |
| SONOFF [SNZB-02](https://www.zigbee2mqtt.io/devices/SNZB-02.html) — Temperature and humidity sensor | ✅ | no | 2026-11-27 |
| SONOFF [SNZB-02LD](https://www.zigbee2mqtt.io/devices/SNZB-02LD.html) — Waterproof sensor with screen and probe | ✅ | no | 2026-11-27 |
| SONOFF [SNZB-04](https://www.zigbee2mqtt.io/devices/SNZB-04.html) — Contact sensor | ✅ | no | 2026-11-27 |
| SONOFF [ZBMINI](https://www.zigbee2mqtt.io/devices/ZBMINI.html) — Zigbee two way smart switch | ✅ | no | 2026-11-27 |
| SONOFF [ZBMINIR2](https://www.zigbee2mqtt.io/devices/ZBMINIR2.html) — Zigbee smart switch | ✅ | no | 2026-11-27 |
| Tuya [TS0205_smoke_2](https://www.zigbee2mqtt.io/devices/TS0205_smoke_2.html) — Smoke sensor | ✅ | paired (Dongle-E) | 2026-11-27 |

**State:** ✅ fully ported (same exposes, options and converters as zigbee-herdsman-converters
26.125.0) · 🟡 partially ported (see notes).

**Verified:** tested on real hardware. `paired` = joined and interviewed, control / reporting not
yet confirmed. `no` = tested only in `cargo test` (exposes compared with zigbee2mqtt, converter
tests).

**Date:** when the port was added.

## Notes

* **SP-EUC01** 🟡: OTA is not ported (herdsman has `ota: true`), so firmware updates aren't offered.
* **HG08007**: the `do_not_disturb` description is from a newer herdsman-converters than 26.125.0.
* **Nous DZ**: `indicator_mode` is also published when the device reports it. zigbee2mqtt's
  converter never matches because the attribute is decoded as `tuyaBacklightMode`.
