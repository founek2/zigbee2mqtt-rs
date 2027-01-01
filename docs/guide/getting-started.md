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
| `arm_arm1176jzf-s_vfp` | `linux-armv6` (in releases after 0.19.2) |
| `x86_64` | `linux-amd64` |

There are no binaries for MIPS routers, nor for ARM ones without a floating-point unit.

For package-based installation, an unofficial [OpenWrt package feed](https://github.com/PriZZZrak/zigbee2mqtt-rs-openwrt)
packages the same release binaries with the web UI and an init script as signed `.ipk` (opkg, OpenWrt 24.10) and
`.apk` (apk, OpenWrt 25.x) packages for `x86_64`, every `aarch64_*` architecture and every `arm_*` architecture with an
FPU (MIPS, ARMv6 and soft-float ARM routers are not covered).

* The binary takes about 25 MB, plus the web UI if you want it. If the router's flash is too small, put it and the
  data directory on a USB drive.
* It needs about 2 MB of RAM of its own with no devices and 8 MB with 100 (see
  [Memory and small devices](memory.md)).
* Set `mqtt.version: 5` and a lower `mqtt.maximum_packet_size` (for example `1048576`, 1 MiB, zigbee2mqtt's
  default). By default a message up to MQTT's maximum (256 MiB) is accepted, and a router can run out of memory
  when someone publishes a very large one under `base_topic`. With MQTT 5 the broker leaves out messages larger
  than the limit; MQTT 3.1.1 (`version: 4`) can't tell the broker a limit.
  ```yaml
  mqtt:
    version: 5
    maximum_packet_size: 1048576
  ```
* A USB coordinator needs the kernel module of its serial chip, for example `kmod-usb-serial-cp210x`,
  `kmod-usb-serial-ch341` or `kmod-usb-acm`. A [network coordinator](coordinators.md#network-coordinators) needs none.

### With Nix or on NixOS

The repository is a Nix flake (`x86_64-linux` and `aarch64-linux`). Its package includes the web UI:

```sh
nix run github:founek2/zigbee2mqtt-rs -- --data data     # run it once
nix profile install github:founek2/zigbee2mqtt-rs        # or install it
```

On NixOS, its module runs it as a service. In your system's `flake.nix`:

```nix
{
  inputs.zigbee2mqtt-rs.url = "github:founek2/zigbee2mqtt-rs";

  outputs = { nixpkgs, zigbee2mqtt-rs, ... }: {
    nixosConfigurations.myhost = nixpkgs.lib.nixosSystem {
      modules = [
        zigbee2mqtt-rs.nixosModules.default
        {
          services.zigbee2mqtt-rs = {
            enable = true;
            settings = {
              mqtt.server = "mqtt://localhost:1883";
              serial.port = "/dev/serial/by-id/usb-...";
              advanced.network_key = "GENERATE";
            };
          };
        }
      ];
    };
  };
}
```

| Option | Default | |
|---|---|---|
| `settings` | `{ }` | settings of `configuration.yaml`, merged into it before each start (see below) |
| `dataDir` | `/var/lib/zigbee2mqtt-rs` | the data directory |
| `user`, `group` | `zigbee2mqtt-rs` | who the service runs as (created when it's the default) |
| `extraArgs` | `[ ]` | [command line](#command-line) options |
| `package` | the flake's | |

* The program changes `configuration.yaml` itself (friendly names and options from the web UI, generated network
  parameters), so `settings` are merged into it rather than replacing it: what `settings` gives wins at each start,
  the rest stays. A `GENERATE` network parameter never replaces the value generated from it.
* `settings` end up in the Nix store, readable by every user. Give secrets as a reference to a file in the data
  directory, such as `mqtt.password = "!secret password"` (read from `secret.yaml`).
* To take over a zigbee2mqtt installation from nixpkgs' `services.zigbee2mqtt`, disable it and set
  `dataDir = "/var/lib/zigbee2mqtt"` with `user` and `group` set to `zigbee2mqtt`. That module keeps devices and
  groups in `devices.yaml` and `groups.yaml`, which zigbee2mqtt-rs doesn't read: move their content into the
  `devices` and `groups` sections of `configuration.yaml` first.
* The service runs sandboxed, with access to the configured serial port only (to any USB or UART serial port
  when `settings` don't give `serial.port`).

The flake also has an overlay (`overlays.default`, the package as `pkgs.zigbee2mqtt-rs`) and a development shell
(`nix develop`).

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
