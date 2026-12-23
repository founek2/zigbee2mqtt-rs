# zigbee-znp

Texas Instruments Z-Stack ZNP: the Monitor and Test (MT) serial protocol
that Z-Stack coordinator firmware speaks, for Z-Stack 3.0.x (CC2530,
CC2531) and 3.x.0 (CC13x2, CC26x2, CC2652).

Published as `zigbee2mqtt-rs-znp`: a patched fork of
[zigbee-znp](https://github.com/pulzar-net/zigbee-bridge) 0.4.2 by Pulzar LLC, maintained in the
[zigbee2mqtt-rs](https://github.com/founek2/zigbee2mqtt-rs) workspace (`crates/znp/`). The fork
adds what zigbee2mqtt-rs needs beyond the original (`AF_INTER_PAN_CTL` for Touchlink).

> [!WARNING]
> This crate is internal to [zigbee2mqtt-rs](https://github.com/founek2/zigbee2mqtt-rs) and is
> published only as a part of it. Its API can have breaking changes in any release, and its
> versions do not follow semantic versioning. Don't depend on it directly; use zigbee2mqtt-rs.

The project intentionally implements the subset of the Monitor and Test API that
zigbee2mqtt-rs uses, driven by real hardware and application requirements rather
than protocol completeness.

```text
Application / Zigbee runtime
        |
   typed ZNP API              message::Request, message::Indication
        |
   MT framing                 frame::
        |
   byte stream                client::Znp (any AsyncRead + AsyncWrite)
        |
 Texas Instruments Z-Stack NCP
```

This crate owns the host-to-NCP conversation and nothing above it. No ZCL, no
ZDO interview logic, no device definitions, no MQTT.

## Using it

- `frame`: MT frames and a streaming decoder.
- `message`: the requests a host sends and the indications the NCP
  sends, typed in both directions.
- `client` (feature `client`, default): an async client, one request at a
  time as MT requires, and every asynchronous frame as an event.
- `tokio-transport` (feature, for the example): opens the serial port with
  `tokio-serial`. The codecs and the client stay independent of the transport:
  `Znp` takes any `AsyncRead + AsyncWrite`.

Try it against your own dongle:

```sh
cargo run -p zigbee2mqtt-rs-znp --features tokio-transport --example startup -- /dev/ttyUSB0
```

That runs coordinator bring-up and prints a pass/fail line per step. Add
`--permit-join` to open the network for four minutes, `--close-join` to close
it again, and `--onoff <nwk> on|off` to command a device that joined. Nothing
in the example writes the dongle's tokens or forms a network.

## Status

Coordinator bring-up is confirmed on real hardware with a **Sonoff Zigbee 3.0
USB Dongle Plus** (ZBDongle-P, CP210x, USB `10c4:ea60`), **Z-Stack 3.x.0**
firmware **2.7.1.20250321** (product 1, transport 2), at 115200 baud with
hardware flow control off.

| step | result |
|---|---|
| serial open | **PASS** |
| CC2652 bootloader skip + `SYS_PING` | **PASS** |
| `SYS_VERSION` | **PASS** — Z-Stack 3.x.0, firmware 2.7.1.20250321 |
| `UTIL_GET_DEVICE_INFO` | **PASS** — coordinator `0x00124b0024c2d400` |
| `ZDO_STARTUP_FROM_APP` | **PASS** while already coordinator (state `0x09`); resuming a stopped coordinator not yet attempted |
| `ZDO_EXT_NWK_INFO` | **PASS** — PAN `0x1a62`, channel 11, extended PAN `0x00124b0024c2d400` |
| `AF_REGISTER` endpoint 1 | **PASS** — already registered |
| `ZDO_MGMT_PERMIT_JOIN_REQ(0)` | **PASS** — join window closed |
| `--permit-join` + a real device joining | **PASS** — `ZDO_TC_DEV_IND` for `0x60a423fffe6eca31` at `0x70f2`, then `ZDO_END_DEVICE_ANNCE_IND` |
| indication decoding | **PASS** — `ZDO_MSG_CB_INCOMING`, `AF_INCOMING_MSG`, `ZDO_TC_DEV_IND` and `ZDO_END_DEVICE_ANNCE_IND` seen during the run |
| `--onoff` (ZCL `genOnOff` via `AF_DATA_REQUEST` + `AF_DATA_CONFIRM`) | not yet — simulator only |
| Z-Stack 3.0.x (CC2531) | not yet |

## Verification

The workspace tests cover the crate's codecs and client against a simulated
Z-Stack 3.x.0 coordinator (`crates/sim`), which speaks MT frames over a byte
stream, and `tests/hardware_regression.rs` pins frames captured from the real
dongle:

```sh
cargo nextest run -p zigbee2mqtt-rs-znp
cargo nextest run --workspace
```

A row in the hardware table above is only marked confirmed if it ran against
the dongle. "The tests pass" is not the same claim.

## Known limitations

- No ZCL or ZDO logic: the crate sends APS payloads and the caller decides what
  goes inside them.
- Z-Stack 3.0.x and 3.x.0 are supported; `Znp::start` rejects other products
  (Z-Stack 1.2 is not supported).
- The `startup` example talks to a serial port at 115200 baud with flow control
  off. Network coordinators (`tcp://`) are handled by zigbee2mqtt-rs's adapter,
  not by this example.
- The request and indication set is the subset zigbee2mqtt-rs uses; it is not a
  complete implementation of the MT API.
- Hardware validation so far covers one dongle and one firmware build. Other
  boards, Z-Stack 3.0.x and sending a command on hardware remain to be tried.

## Protocol references

Texas Instruments' [Z-Stack Monitor and Test API][mt] (SWRA198, revision
1.178) is the authority for the MT frames. Command ids, layouts and indication
behaviour were cross-checked against [zigbee-herdsman]'s Z-Stack adapter (MIT,
© Koen Kanters and contributors), a mature behavioural reference, and against
traffic from a real dongle.

[mt]: https://software-dl.ti.com/simplelink/esd/simplelink_cc13x2_26x2_sdk/5.20.00.52/exports/docs/zigbee/Z-Stack%20Monitor%20and%20Test%20API.pdf
[zigbee-herdsman]: https://github.com/Koenkk/zigbee-herdsman

License: MIT (see `LICENSE`).
