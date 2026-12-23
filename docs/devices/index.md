---
description: "The 4576 Zigbee device definitions of zigbee2mqtt-rs: search by vendor, model or description."
title: Supported devices
---

# Supported devices

Devices whose zigbee-herdsman-converters definition is ported to a Rhai script in
[`crates/devices/definitions/`](../../crates/devices/definitions/). Each device has a page with
how it is recognized, its exposes and options. A few devices that zigbee2mqtt doesn't have are
marked *Not in zigbee2mqtt*; their page says where the definition comes from. Nous E14 and C1 are
white labels without a fingerprint: zigbee2mqtt shows those devices as Tuya
TS0601_vibration_alarm_sensor and TS0044.

- **State:** ✅ fully ported (same exposes, options and converters as zigbee-herdsman-converters
  26.139.0), 🟡 partially ported (the device's page says what is left out).
- **Verified:** tested on real hardware. `paired` means joined and interviewed, control and
  reporting not yet confirmed. `no` means tested only in `cargo test` (exposes compared with
  zigbee2mqtt, converter tests).
- **Ported:** when the port was added.

Your device isn't here? [Support new devices](../device-support/support-new-devices.md) shows how
to add it yourself.

<script setup>
import DeviceList from './DeviceList.vue'
</script>

<DeviceList />

## Not ported yet

188 of the 4739 definitions in zigbee-herdsman-converters 26.139.0 are not ported yet, in 80
vendor files: 53 partly ported and 27 untouched. Most need vendor-specific converters or building
blocks scripts don't have yet; the biggest gaps are Sunricher (13), Candeo (11), Livolo (10),
Ubisys (9), Develco (7), and Nodon, Sber and Yokis (6 each). The
[device porting plan](../device-porting-plan.md) lists them in batches.
