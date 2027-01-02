Also matches `C-ZB-LC20-DIM`, `C-ZB-LC20v2-DIM`. ZHA's quirk
`zhaquirks/candeo/smart_led_controllers.py` (zha-quirks 2.6.0) handles these IDs together with the
ones zigbee2mqtt lists for this device; zigbee2mqtt doesn't know them and leaves such a device
unsupported. Not tested on hardware.
