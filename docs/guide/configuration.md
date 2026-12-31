---
description: "Configure zigbee2mqtt-rs with zigbee2mqtt's configuration.yaml: an example configuration and where to find every setting."
---

# Configuration

zigbee2mqtt-rs reads `configuration.yaml` from its data directory (`data`, `--data DIR`, `/app/data` in Docker),
in the same format as zigbee2mqtt. An existing zigbee2mqtt data directory works as it is: make a backup first.

## Example

A start: set `serial.port` to your coordinator and `mqtt.server` to your broker.

<<< @/../examples/configuration.yaml

Every setting, with its default and what it does: [Settings reference](../reference/settings.md).

## Good to know

- **Changes** made in the web UI (or with `bridge/request/options`) apply right away, except those marked *Restart
  required* in the reference: the web UI then asks for a restart.
- **Environment variables** override settings: `ZIGBEE2MQTT_CONFIG_` and the setting's path in capitals
  (`ZIGBEE2MQTT_CONFIG_SERIAL_PORT`, `ZIGBEE2MQTT_CONFIG_MQTT_SERVER`); the reference names each. They are never
  written to `configuration.yaml`, and a setting a variable sets can't be changed in the web UI.
- **`frontend`, `homeassistant` and `availability`** are off unless they have `enabled: true`, as in zigbee2mqtt 2.x
  (`frontend: true` is refused; an older file is migrated, see below).
- **Older files** (zigbee2mqtt 1.x, or a `version` below 5) are migrated at start: see
  [Migrating an older file](#migrating-an-older-file).
- **Secrets** can live in `secret.yaml` next to `configuration.yaml`: `password: '!secret password'`.
- **Defaults that differ from zigbee2mqtt**: logs go to the console only (add `file` to `advanced.log_output` for log
  files), and devices asking for a firmware update don't trigger an update check (`ota.disable_automatic_update_check`).
  Other differences: [Compatibility](../reference/compatibility.md#configuration).

## Migrating an older file

`version` at the top of `configuration.yaml` says which format the file is in. The current one is `version: 5`, the
format of zigbee2mqtt 2.x; a file without `version` is one of zigbee2mqtt 1.x. At start, before the settings are read,
zigbee2mqtt-rs brings an older file to version 5, as zigbee2mqtt does, one version at a time:

| Step | What changes |
|---|---|
| 1.x → 2 | Moved settings go to their new place: `advanced.baudrate` and `advanced.rtscts` to `serial`, `advanced.homeassistant_discovery_topic` and `advanced.homeassistant_status_topic` to `homeassistant`, `experimental.transmit_power` and `experimental.output` to `advanced`, `whitelist` to `passlist`, `ban` to `blocklist`. A value already at the new place wins. `log_level: warn` becomes `warning`. Retired settings are removed: `permit_join`, the legacy API, triggers and entity attributes, `advanced.availability_*`, `advanced.report`, `advanced.soft_reset_timeout`, `ota.ikea_ota_use_test_url`, `device_options.legacy`, `external_converters`, the `experimental` section, `retrieve_state` of devices and groups, and `devices` of groups (members are kept in the database, not in this file). |
| 2 → 3 | `frontend`, `homeassistant` and `availability` become objects: `true` / `false` become `enabled: true` / `false`, and an object without `enabled` gets `enabled: true`, so a section that was on stays on. |
| 3 → 4 | Device icons given as base64 data are saved as image files in `device_icons/`, and the device's `icon` names the file. |
| 4 → 5 | The firmware update state cached in `state.json` (and in zigbee2mqtt-rs's `state-v2.json`) is cleared; the next update check fills it in again. |

What the migration leaves behind, in the data directory:

- **A backup per step:** `configuration_backup_v1.yaml` to `configuration_backup_v4.yaml`, each holding the file as it
  was before the migration. To go back, copy one over `configuration.yaml` (and run a version that reads it).
- **Notes per step:** `migration-1-to-2.log` and so on, listing what the step changed, in zigbee2mqtt's words. The
  log says where they were written. Read them: a removed setting may need doing another way (`permit_join`, for
  example: joins are permitted in the web UI).
- **The migrated file**, written once at the end with `version: 5`. Like zigbee2mqtt, the rewrite doesn't keep comments
  or the file's layout; the backups do.

A file with another `version` (a later zigbee2mqtt's, or a mistyped one) is not touched, and the start stops with
zigbee2mqtt's message: `Your configuration.yaml has an unsupported version 7, expected one of undefined,2,3,4,5.`
If a step fails (an icon that can't be saved), the start stops and `configuration.yaml` stays as it was; a state file
that can't be read only logs an error, and the migration goes on.
