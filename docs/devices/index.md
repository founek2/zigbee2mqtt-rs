---
description: "The {coverage.definitions} Zigbee device definitions of zigbee2mqtt-rs: search by vendor, model or description."
title: Supported devices
# no outline: the device list gets the page's whole width
aside: false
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
import { data as coverage } from './coverage.data'
import { data as zha } from './zha-coverage.data'
</script>

<DeviceList />

## Not ported yet

<p v-if="coverage.missing === 0">
Every definition of zigbee-herdsman-converters {{ coverage.herdsman_version }} is ported.
</p>
<p v-else>
{{ coverage.missing }} of the {{ coverage.herdsman }} definitions in zigbee-herdsman-converters
{{ coverage.herdsman_version }} are not ported yet ({{ coverage.percent }}% are), in
{{ coverage.files_partial + coverage.files_untouched }} vendor files: {{ coverage.files_partial }}
partly ported and {{ coverage.files_untouched }} untouched. Most need vendor-specific converters or
building blocks scripts don't have yet; the biggest gaps are {{ coverage.biggest }}.
</p>

The [device porting plan](../device-porting-plan.md) lists what is left in batches.

## Devices of ZHA

<p>
Of the {{ zha.zha }} devices that ZHA's quirks (zha-quirks {{ zha.zha_quirks_version }}) handle,
{{ zha.supported }} match a definition here ({{ zha.percent }}%)<span v-if="zha.missing > 0">; the
vendors with the most left are {{ zha.biggest }}</span>. ZHA supports devices without a quirk from
their clusters alone, as the definitions generated here do; those aren't counted.
</p>
