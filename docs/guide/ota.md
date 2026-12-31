---
description: "Over-the-air firmware updates of Zigbee devices with zigbee2mqtt-rs, from the web UI or the zigbee2mqtt bridge API, using the same OTA index as zigbee2mqtt."
---

# OTA updates

zigbee2mqtt-rs updates the firmware of Zigbee devices over the air, like zigbee2mqtt. Firmware images come from
the [zigbee-OTA](https://github.com/Koenkk/zigbee-OTA) index, the same one zigbee2mqtt uses. Only devices whose
definition supports OTA can be updated; their device page says so.

## Updating a device

1. Open the **OTA** page of the web UI.
2. Press **Check** next to the device. It is asked for its firmware version, which is compared with the index.
3. If a newer version exists, press **Update**. The image is downloaded, verified and sent to the device; the page
   shows the progress and the remaining time. When the device restarts, it is configured again.

An update can take from a few minutes to over an hour, depending on the image size and the network. Battery
powered devices only take part while they are awake: wake them (press a button) if the check or the update doesn't
start.

Instead of waiting, you can **schedule** an update: it starts the next time the device asks for new firmware on
its own, and it survives a restart.

The same works over MQTT with zigbee2mqtt's requests, `bridge/request/device/ota_update/check`, `.../update` and
`.../schedule` (see the [API reference](../reference/api.md)).

## Settings

Nothing needs to be configured. To change the defaults:

```yaml
ota:
  # Check for a new version when a device asks for one on its own,
  # at most once per update_check_interval minutes.
  disable_automatic_update_check: false
  update_check_interval: 1440
  # Your own images, tried before the zigbee-OTA index.
  zigbee_ota_override_index_location: my_index.json
```

All OTA settings are in the [Settings reference](../reference/settings.md#ota).

## Your own firmware

To install a firmware image that isn't in the zigbee-OTA index, put it in the data directory (next to
`configuration.yaml`) and list it in your own index, `my_index.json` in the example above:

```json
[
  { "url": "ota/my_firmware.ota", "releaseNotes": "Fixes the reporting interval" }
]
```

`url` is a path relative to the data directory or a web address. The model and version are read from the image
itself. Entries of your index win over the zigbee-OTA index. The index location can also be a web address.

## Good to know

* Updates never start on their own: only **Update** or a scheduled update installs firmware.
* Unlike zigbee2mqtt, zigbee2mqtt-rs doesn't check for new versions when a device asks for one
  (`disable_automatic_update_check` is `true` by default). Set it to `false` to see available updates without
  pressing **Check**.
* Unlike zigbee2mqtt, zigbee2mqtt-rs doesn't interview the device again after an update (a sleeping device would
  fail it). If the new firmware adds features that don't show up, interview the device again from its page in
  the web UI.
* The download of an index or an image is given up after five minutes, so a web server that doesn't answer can't
  block further updates of the device.
* OTA updates have been tested against a simulated device only so far.
