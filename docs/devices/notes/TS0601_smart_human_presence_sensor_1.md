Also matches `TS0601` from `_TZE200_ar0slwnd`, `TS0601` from `_TZE200_mrf6vtua`, `TS0601` from
`_TZE200_sfiy5tfs`. ZHA's quirk `zhaquirks/tuya/tuya_motion.py` (zha-quirks 2.6.0) handles these IDs
together with the ones zigbee2mqtt lists for this device; zigbee2mqtt doesn't know them and leaves
such a device unsupported. Not tested on hardware.
