---
layout: home
title: 'zigbee2mqtt-rs: zigbee2mqtt in Rust'
titleTemplate: false

hero:
  name: zigbee2mqtt-rs
  text: zigbee2mqtt in Rust
  tagline: The same MQTT and WebSocket API as zigbee2mqtt, in a single binary using a few MB of memory.
  image:
    src: /logo.webp
    alt: zigbee2mqtt-rs logo, a crab dressed as a bee
  actions:
    - theme: brand
      text: Get started
      link: /guide/getting-started
    - theme: alt
      text: Supported devices
      link: /devices/
    - theme: alt
      text: GitHub
      link: https://github.com/founek2/zigbee2mqtt-rs

features:
  - title: Drop-in replacement
    details: Same MQTT topics, payloads and WebSocket API, so the zigbee2mqtt web UI and Home Assistant work unchanged. Your configuration.yaml and database.db are used as they are.
    link: /reference/compatibility
  - title: Small footprint
    details: 2–8 MB of memory instead of 130 MB. Runs next to Home Assistant on small hosts such as a Raspberry Pi Zero, or even on an OpenWrt router.
  - title: '{coverage.definitions} device definitions'
    details: Ported 1:1 from zigbee-herdsman-converters to Rhai scripts, compiled only for the devices you pair.
    link: /devices/
  - title: Your own devices
    details: Write a definition in Rhai, edit it in the web UI's Dev console and use it without a restart.
    link: /device-support/support-new-devices
---

## Why

Remember when you could run Zigbee2mqtt (Z2M) on a Raspberry Pi Zero without encountering memory issues? Or would you simply prefer to run your home automation/Zigbee software without using up more than 4 GB of RAM? I know I do.

I personally love Zigbee2mqtt and the ability to run devices from multiple vendors. However, most of the time it does very little work yet still consumes 120 MB, making it difficult to fit into even 1 GB. Home Assistant (HA) now recommends a minimum of 2 GB. With memory shortages and prices up by 200%, experimenting with Zigbee is becoming increasingly expensive.

So I thought: why not rewrite this in Rust? Although Rust is a compiled language, the device definitions are written in a dynamic language, meaning anyone can tweak them without touching Rust or compiling, as we are used to with Zigbee2mqtt.

What did this achieve? Lower memory usage, size and CPU usage.

| Measurement  | zigbee2mqtt | zigbee2mqtt-rs | Improvement  |
| ------------ | ----------- | -------------- | ------------ |
| Memory usage | 130 MB      | 2–8 MB         | 16–65x less  |
| Files        | 7 361       | 1              | 7 361x fewer |
| Size         | 146 MB      | 28 MB          | 5x smaller   |

Size is the size of the Docker image (`linux/amd64`, unpacked): `koenkk/zigbee2mqtt` 2.14.4 and
`founek2/zigbee2mqtt-rs`. How memory grows with the number of devices, and why it fits on a router, is in
[Memory and small devices](guide/memory.md).
