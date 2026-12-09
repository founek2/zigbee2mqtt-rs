# Custom cluster attributes lack herdsman's `write` / `min` / `max`

Status: **open**, found on 2026-12-09 by the bridge snapshot test (migration step 8.4).

## Problem

herdsman-converters' `deviceAddCustomCluster` gives each attribute herdsman's metadata, e.g.
SONOFF SNZB-02P:

```js
temperatureCalibration: {name: "temperatureCalibration", ID: 0x2003, type: Zcl.DataType.INT16, write: true, min: -32768},
```

zigbee2mqtt publishes it in `bridge/definitions` (`custom_clusters`), where the frontend's Dev
console reads it.

`CustomAttribute` (`crates/protocol/src/zcl/clusters.rs`) now has `write`, `min` and `max`, and the Rhai
`custom_cluster(..)` reads them (`#{ id, type, write: true, min: -32768 }`). But the
`custom_cluster(..)` calls in the device scripts (425 in 287 files under `devices/`) were ported
without them. So `bridge/definitions` leaves these keys out for those devices. Only the devices of
the snapshot test are fixed: `devices/sonoff/snzb_02p.rhai`, and Lumi's `manuSpecificLumi`
(`lumi::manu_specific_cluster()`, now also in `devices/aqara/sp_euc01.rhai` as in its
definition).

herdsman also has `default`, `length`, `minLen` and `maxLen` on some attributes, which
`CustomAttribute` doesn't hold yet.

## To do

1. Extract the attributes of every `deviceAddCustomCluster` call from herdsman-converters
   (run its definitions as the `bridge-snapshots` harness does and read `device.customClusters`
   after the `start` event, rather than parsing the TypeScript).
2. Add the missing fields to the scripts' `custom_cluster(..)` maps, and to the native clusters
   (`vendors/*/mod.rs`, e.g. SONOFF's `ewelink_cluster`, Philips, Shelly), mechanically.
3. Check: compare each definition's `custom_clusters` with herdsman-converters', for example as
   part of the `migrate-converter` harness.
