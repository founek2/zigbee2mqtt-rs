---
description: "Install zigbee2mqtt-rs as a drop-in replacement for zigbee2mqtt: swap the Docker image or run cargo install, and keep your configuration.yaml and database.db."
---

# Getting started

zigbee2mqtt-rs is a drop-in replacement for zigbee2mqtt: the same `configuration.yaml`, `database.db`, MQTT topics
and web UI, in a single small binary.

## Coming from zigbee2mqtt

1. Stop zigbee2mqtt: only one program can use the coordinator.
2. **Back up its data directory.**
3. Replace the image, keeping everything else of the container:

   ```yaml
   services:
     zigbee2mqtt:
       image: docker.io/founek2/zigbee2mqtt-rs:latest # was koenkk/zigbee2mqtt
   ```

4. Start it. The paired devices, groups and settings are taken over; the web UI is at the same address.

zigbee2mqtt-rs keeps the device state in `state-v2.json` next to zigbee2mqtt's `state.json`, which it reads only
once. Going back to zigbee2mqtt works, it starts from its own older state.

## New installation

With Docker: see [Docker](docker.md). Without it:

```sh
cargo install zigbee2mqtt-rs
mkdir data && curl -o data/configuration.yaml \
  https://raw.githubusercontent.com/founek2/zigbee2mqtt-rs/main/examples/configuration.yaml
# set serial.port and mqtt.server in data/configuration.yaml, see Configuration
zigbee2mqtt-rs --data data
```

Then open the web UI at `http://localhost:8080`. It isn't part of the crate: fetch it into `assets/` with
[`scripts/fetch-assets.sh`](../../scripts/fetch-assets.sh), or use the Docker image, which includes it.

Next: [Configuration](configuration.md) and your [coordinator](coordinators.md).

### As a systemd service

Like zigbee2mqtt, zigbee2mqtt-rs tells systemd when it has started and when it stops (`Type=notify`), and feeds
its watchdog when `WatchdogSec` is set, so systemd restarts it if it hangs.
`/etc/systemd/system/zigbee2mqtt-rs.service`:

```ini
[Unit]
Description=zigbee2mqtt-rs
After=network.target

[Service]
Type=notify
ExecStart=/home/pi/.cargo/bin/zigbee2mqtt-rs --data /home/pi/zigbee2mqtt-rs/data
WorkingDirectory=/home/pi/zigbee2mqtt-rs
User=pi
Restart=on-failure
WatchdogSec=60s

[Install]
WantedBy=multi-user.target
```

Then `sudo systemctl enable --now zigbee2mqtt-rs`, and `journalctl -u zigbee2mqtt-rs -f` for the log.
A restart from the web UI happens in the same process, so systemd keeps the service running meanwhile.

### On an OpenWrt router

A router with an ARM or x86 processor can run zigbee2mqtt-rs without Docker. The binaries of the
[releases](https://github.com/founek2/zigbee2mqtt-rs/releases) are static, so they don't depend on OpenWrt's
libraries. Pick one by the package architecture (`DISTRIB_ARCH` in `/etc/openwrt_release`):

| OpenWrt | Binary |
|---|---|
| `aarch64_*` | `linux-arm64` |
| `arm_cortex-a*` with `vfp` or `neon` in its name | `linux-armv7` (in releases after 0.19.0) |
| `x86_64` | `linux-amd64` |

There are no binaries for MIPS routers, nor for ARM ones without a floating-point unit.

For package-based installation, an unofficial [OpenWrt package feed](https://github.com/PriZZZrak/zigbee2mqtt-rs-openwrt)
packages the same release binaries with the web UI and an init script as signed `.ipk` (opkg, OpenWrt 24.10) and
`.apk` (apk, OpenWrt 25.x) packages for `x86_64`, every `aarch64_*` architecture and every `arm_*` architecture with an
FPU (MIPS, ARMv6 and soft-float ARM routers are not covered).

* The binary takes about 25 MB, plus the web UI if you want it. If the router's flash is too small, put it and the
  data directory on a USB drive.
* A USB coordinator needs the kernel module of its serial chip, for example `kmod-usb-serial-cp210x`,
  `kmod-usb-serial-ch341` or `kmod-usb-acm`. A [network coordinator](coordinators.md#network-coordinators) needs none.

## Command line

<<< ./help.txt

The log level is `advanced.log_level`; `RUST_LOG=zigbee2mqtt_rs=debug` overrides it.

## Run from source

```sh
./scripts/fetch-assets.sh        # the web UI and the settings schema into ./assets
mkdir -p data && cp examples/configuration.yaml data/
cargo run --release -- --data data
```

The device definitions are compiled into the binary; `--devices crates/devices/definitions` uses the scripts
directly, so changes need no rebuild.
