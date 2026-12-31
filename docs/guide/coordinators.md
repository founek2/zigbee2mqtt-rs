---
description: "Zigbee coordinators supported by zigbee2mqtt-rs: EmberZNet (EZSP 13 to 19, e.g. Sonoff ZBDongle-E), Texas Instruments Z-Stack (CC2652, Sonoff ZBDongle-P) and dresden elektronik deCONZ (ConBee, RaspBee), with a configuration example for each."
---

# Coordinators

The coordinator is set under `serial` in `configuration.yaml`. Use the stable `/dev/serial/by-id/...` path of your
dongle (`ls /dev/serial/by-id/`) rather than `/dev/ttyUSB0`. All settings: [Settings reference](../reference/settings.md#serial).

## EmberZNet

Silicon Labs EmberZNet 7.4.x or newer (EZSP 13+), e.g. Sonoff ZBDongle-E. Tested on hardware with EmberZNet 7.4.1,
8.0.x, 8.2.x and 9.1.x.

```yaml
serial:
  port: /dev/serial/by-id/usb-ITEAD_SONOFF_Zigbee_3.0_USB_Dongle_Plus_V2_xxxxxxxx-if00-port0
  adapter: ember
```

## Z-Stack

Texas Instruments Z-Stack 3.x.0 / 3.0.x: CC2652P / CC2652R / CC1352P, e.g. Sonoff ZBDongle-P, SMLIGHT, Electrolama.
Tested on hardware with a Sonoff ZBDongle-P and Z-Stack 3.x.0 firmware 2.7.1.20250321 for coordinator
bring-up, network parameters, endpoint registration, opening and closing the join window and a real device
joining; commanding a device is still tested against a simulator only ([known gaps](../reference/compatibility.md#coordinators)).

```yaml
serial:
  port: /dev/serial/by-id/usb-ITead_Sonoff_Zigbee_3.0_USB_Dongle_Plus_xxxxxxxx-if00-port0
  adapter: zstack
```

## deCONZ

dresden elektronik ConBee, ConBee II, ConBee III, RaspBee, RaspBee II. Tested against a simulator only.

```yaml
serial:
  port: /dev/serial/by-id/usb-dresden_elektronik_ingenieurtechnik_GmbH_ConBee_II_xxxxxxxx-if00
  adapter: deconz
  baudrate: 115200 # ConBee II and III
```

A RaspBee on a Raspberry Pi's GPIO header is `port: /dev/ttyAMA0`.

## Network coordinators

Adapters on the network (SLZB-06, ser2net, ...) are reached over TCP, with any of the adapters above:

```yaml
serial:
  port: tcp://192.168.1.20:6638
  adapter: ember
```

## Moving from zigbee2mqtt

Keep `advanced.pan_id`, `ext_pan_id`, `network_key` and `channel` from your zigbee2mqtt `configuration.yaml`, and
copy its `database.db` and `coordinator_backup.json`: the network is then resumed as it is, and paired devices keep
working.

::: warning
Like zigbee2mqtt, network settings that don't match the coordinator's network make it form a new one: every device
has to be paired again (`database.db` is saved as `database.db.backup`). Make a backup of the data directory first.
:::

A lost coordinator (unplugged, TCP connection closed) stops zigbee2mqtt-rs with an error, as zigbee2mqtt. Run it
under a supervisor that restarts it: systemd `Restart=on-failure`, Docker `restart: unless-stopped`.

::: details How the network is started
zigbee2mqtt-rs starts the network as zigbee-herdsman does:

- **EmberZNet**: a network on the dongle that matches `configuration.yaml` is resumed (a different `channel` is
  changed over the air). Otherwise the dongle leaves it, and the network is restored from `coordinator_backup.json`
  when that matches the configuration, else a new one is formed.
- **Z-Stack**: the same, except that when the adapter matches `coordinator_backup.json` but not the configuration,
  the start stops with an error, so a typo in `configuration.yaml` can't wipe the network.
- **deCONZ**: the configured parameters are written to the stick when they differ (with the coordinator address and
  frame counter of a matching `coordinator_backup.json`); the network is never reset and `database.db` is kept.

`coordinator_backup.json` (zigbee2mqtt's format) is written after a new network is formed, when it is missing, once a
day and at shutdown.

As with zigbee-herdsman, a `coordinator_backup.json` that can't be read (its owner changed, for example) stops the
start with an error instead of counting as no backup, so no new network is formed in place of the backed up one. With
EmberZNet, a backup written by another stack (after moving from a Z-Stack dongle) stops every start as well: move it
away to go on. Z-Stack also reads the older backup format of early zigbee2mqtt 1.x versions.
:::
