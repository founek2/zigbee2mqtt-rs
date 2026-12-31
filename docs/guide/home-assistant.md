---
description: "Home Assistant MQTT discovery in zigbee2mqtt-rs: the same entities, unique IDs and discovery topics as zigbee2mqtt."
---

# Home Assistant

zigbee2mqtt-rs announces your devices to Home Assistant through
[MQTT discovery](https://www.home-assistant.io/integrations/mqtt/#mqtt-discovery), exactly like zigbee2mqtt.
Home Assistant needs its MQTT integration connected to the same broker.

## Enable it

```yaml
homeassistant:
  enabled: true
```

As in zigbee2mqtt 2.x, `homeassistant: true` isn't accepted: `enabled: true` turns it on. The other options (discovery and status topics, event entities, the legacy action
sensor) are in the [Settings reference](../reference/settings.md#homeassistant).

## What you get

* **Devices**: every supported device, with an entity for each of its values (lights, switches, sensors, covers,
  climate, locks, ...), plus `last_seen` when enabled and a firmware update entity for devices that support
  [OTA updates](ota.md).
* **Groups**: a light, switch, lock or cover entity for each group with members.
* **The bridge**: its connection state, permit join, version and more.
* **Actions** (button presses): device triggers for automations. With `experimental_event_entities: true` also
  event entities.

The entities, their IDs and unique IDs are the same as zigbee2mqtt's. Switching from zigbee2mqtt keeps your
entities, automations and dashboards as they are.

Renaming or removing a device or group updates Home Assistant too. To change the entity IDs on a rename, tick
**Update Home Assistant entity ID** in the web UI.

## Per device

In `configuration.yaml`, under the device:

```yaml
devices:
  '0x00158d0001234567':
    friendly_name: hallway_sensor
    # Leave this device out of Home Assistant:
    homeassistant: false
```

Or keep it and change what is announced, as in zigbee2mqtt:

```yaml
    homeassistant:
      name: Hallway
      temperature:            # an entity, by its object ID
        name: Hallway temperature
      battery: null           # leave this entity out
```

Set [`frontend.url`](../reference/settings.md#frontend-url) to make the device pages in Home Assistant link to the
web UI.

## Good to know

* When Home Assistant restarts, zigbee2mqtt-rs notices and publishes the current states again.
* Entities of devices removed while zigbee2mqtt-rs wasn't running are cleaned up at the next start.
