# zigbee2mqtt-rs

[![zigbee2mqtt devices ported](https://img.shields.io/endpoint?url=https%3A%2F%2Ffounek2.github.io%2Fzigbee2mqtt-rs%2Fbadges%2Fdevices.json)](https://founek2.github.io/zigbee2mqtt-rs/devices)
[![ZHA devices supported](https://img.shields.io/endpoint?url=https%3A%2F%2Ffounek2.github.io%2Fzigbee2mqtt-rs%2Fbadges%2Fzha.json)](https://founek2.github.io/zigbee2mqtt-rs/devices#devices-of-zha)

zigbee2mqtt written in Rust. It uses the same WebSocket API and MQTT as the JavaScript version (the
API that Home Assistant's integration uses), so it can replace zigbee2mqtt, with its web UI and
your existing data directory. This makes it possible to run everything on a single computer with
512 MB of RAM, such as a Raspberry Pi Zero, or even on your
[OpenWrt router](https://founek2.github.io/zigbee2mqtt-rs/guide/getting-started#on-an-openwrt-router).

The device converters stay dynamic: the definitions are ported 1:1 from
[zigbee-herdsman-converters](https://github.com/Koenkk/zigbee-herdsman-converters) to
[Rhai](https://rhai.rs) scripts ([crates/devices/definitions](./crates/devices/definitions/)), with
room for devices zigbee2mqtt doesn't have, and only the scripts of paired devices are compiled at
startup, mostly into native Rust.

| Measurement  | zigbee2mqtt | zigbee2mqtt-rs | Improvement  |
| ------------ | ----------- | -------------- | ------------ |
| Memory usage | 130 MB      | 2–8 MB         | 16–65x less  |
| Files        | 7 361       | 1              | 7 361x fewer |
| Size         | 146 MB      | 28 MB          | 5x smaller   |

Size is the size of the Docker image (`linux/amd64`, unpacked): `koenkk/zigbee2mqtt` 2.14.4 and
`founek2/zigbee2mqtt-rs`.

**Documentation: <https://founek2.github.io/zigbee2mqtt-rs/>**

## Quick start

Replace the Docker image `koenkk/zigbee2mqtt` with
`docker.io/founek2/zigbee2mqtt-rs:latest`, or install it with
`cargo install zigbee2mqtt-rs` or
[Nix](https://founek2.github.io/zigbee2mqtt-rs/guide/getting-started#with-nix-or-on-nixos) (a NixOS module
included). Your zigbee2mqtt data directory is used as it is.

> It should work out of the box, but always back up your data first.

* [Getting started](https://founek2.github.io/zigbee2mqtt-rs/guide/getting-started) and
  [Docker](https://founek2.github.io/zigbee2mqtt-rs/guide/docker)
* [Supported coordinators](https://founek2.github.io/zigbee2mqtt-rs/guide/coordinators):
  EmberZNet (EZSP v13+, e.g. Sonoff ZBDongle-E), Z-Stack 3.x (e.g. Sonoff ZBDongle-P) and deCONZ (ConBee,
  RaspBee)
* [Supported devices](https://founek2.github.io/zigbee2mqtt-rs/devices): nearly all of zigbee2mqtt's
  (the badge above shows how many are ported), and a few it doesn't have
* [Adding a device that isn't supported yet](https://founek2.github.io/zigbee2mqtt-rs/device-support/support-new-devices)
* [Compatibility with zigbee2mqtt](https://founek2.github.io/zigbee2mqtt-rs/reference/compatibility)
  and the [MQTT / WebSocket API](https://founek2.github.io/zigbee2mqtt-rs/reference/api)

The documentation is built from [`docs/`](./docs/) with VitePress: `cd docs && npm ci && npm run dev`
(`npm run devices` first for the device pages, which are generated from the definitions).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md): setup, where to start, the checks before a pull request
and the commit message format.

## License

MIT, see [LICENSE](LICENSE). The zigbee2mqtt web UI (windfront) and settings schema used at runtime are GPL-3.0
zigbee2mqtt artifacts; they are not part of this repository or the crate and are downloaded by
`scripts/fetch-assets.sh` (or the Docker build).
