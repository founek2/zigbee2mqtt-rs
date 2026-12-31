# Changelog

All notable changes to this project are documented here.

The format is based on [Keep a Changelog]. As a crate internal to zigbee2mqtt-rs,
its versions do not follow semantic versioning: breaking changes may land in any
release.

Entries record whether a change was verified on real hardware, because in this
project "implemented" and "seen to work on a device" are different claims.

[Keep a Changelog]: https://keepachangelog.com/en/1.1.0/

## [Unreleased]

### Added

- Touchlink's inter-PAN frames, as `zigbee-herdsman` sends and receives them:
  `SetLogicalAndRadioChannel` (`0x00b9`), `SendRawMessage` (`0x0051`, the id
  `zigbee-herdsman` uses for every version) and the `macFilterMatchMessageHandler`
  callback (`Callback::MacFilterMatchMessage`, `0x0046`) in its three layouts
  (EZSP 13, 14 to 17, 18 on), with `ProtocolVersion::has_mac_filter_value`. **Not
  yet verified on hardware.**
- `SlStatus::BUSY`, `ALLOCATION_FAILED`, `ZIGBEE_DELIVERY_FAILED`,
  `ZIGBEE_MAX_MESSAGE_LIMIT_REACHED` and the narrow `EMBER_NO_BUFFERS`,
  `EMBER_DELIVERY_FAILED`, `EMBER_MAX_MESSAGE_LIMIT_REACHED`, `EMBER_NETWORK_BUSY`,
  with `is_busy` and `is_max_message_limit_reached` matching either width (as
  `zigbee-herdsman` maps `NETWORK_BUSY` to `BUSY`). For send retries; **not yet
  verified on hardware.**

### Changed

- `Callback::TrustCenterJoin::decision` is a `JoinDecision` (`EmberJoinDecision`, with
  `DENY_JOIN` and the other values of `zigbee-herdsman`) instead of a `u8`. **Not yet verified
  on hardware** (a denied join).
- A link that fails stays failed, as in `zigbee-herdsman`'s `ash.ts`: once connected, an
  RSTACK (the NCP reset on its own) is `AshError::NcpReset` and an ERROR frame
  `AshError::NcpError`, both worded as `zigbee-herdsman` logs them, and six expiries of the
  acknowledgement timer in a row are `AshError::AckTimeouts`; `Connection::fault` keeps it until
  the next reset. While connecting, an RSTACK of another ASH version fails the handshake
  (`AshError::UnsupportedVersion`), one of another reset code is ignored, and an ERROR is only
  logged.
- `Ncp::fault`: the first error after which the NCP needs a reset (`EzspError::needs_reset`,
  `zigbee-herdsman`'s `ncpNeedsResetAndInit`); every command and poll returns it from then on.
- `COMMAND_TIMEOUT` is `zigbee-herdsman`'s response timeout, 14.4 s (was 5 s).
- ASH acknowledges and resends as `zigbee-herdsman`'s `ash.ts`: an acknowledgement
  timer of 400 to 2400 ms (800 at first, doubled on each expiry, otherwise following
  the measured time) runs while a frame is unacknowledged; on its expiry or a NAK every
  unacknowledged frame is resent (`Outbound::Resend`), and the sixth expiry in a row
  fails the link (`AshError::AckTimeouts`, `MAX_TIMEOUTS`). The per-frame limit
  `MAX_RETRANSMITS` and `Connection::retransmit_oldest` are gone; `send_data` and
  `on_frame` take the time, and `ack_deadline` / `on_ack_timeout` drive the timer, which
  `Ncp` runs while it waits. An out-of-sequence data frame, a frame that didn't decode and
  an ack number for a frame never sent are answered with one NAK until the frame
  expected arrives; a resent duplicate is acknowledged. **Not yet verified on hardware.**

### Deprecated

- `EzspError::NotConnected`, which was never returned.

### Fixed

- A command too long to send no longer blocks every later one. Its frame is
  encoded and measured before it takes a sequence, so it fails alone with
  `FrameTooLong` (`zigbee-herdsman`'s `ERROR_COMMAND_TOO_LONG`), and
  `Connection::send_data` refuses a payload above `MAX_DATA_FIELD_LEN` with
  `AshError::TooLong` before it takes a frame number.
- The ASH data field and the EZSP frame carry up to 220 bytes, as
  `zigbee-herdsman`'s `ASH_MAX_DATA_FIELD_LEN` and `EZSP_MAX_FRAME_LENGTH`. Frames
  of 129 to 220 bytes (a unicast with an APS payload above about 110 bytes) were
  refused before, in both directions. **Not yet verified on hardware.**

## [0.2.1]

### Added

- `Ncp::wait_readable`: a cancel-safe wait for the NCP to send something. It
  only reads and keeps the bytes for the next `poll` / `command`, so it can sit
  in a `select!` next to the caller's own work; `poll(Duration::ZERO)` then
  processes what it read. Replaces polling with a short timeout, which woke an
  idle host many times a second. `poll` and `command` are unchanged, except
  that they process bytes read by `wait_readable` first. Covered by
  `tests/wait_readable.rs`; **not yet verified on hardware.**

## [0.2.0]

EZSP 14 support, from captures on `EmberZNet` 8.0.2 (stack version `0x8020`).
Each fix has a regression test in `tests/hardware_regression_ezsp14.rs` built
from the captured frame, or a byte-level test where only the layout was known.

### Fixed

- `SlStatus::NETWORK_UP`, `NETWORK_DOWN` and `NOT_JOINED` are `0x0015`,
  `0x0016` and `0x0017` (`sl_status.h`, `zigbee-herdsman`'s `SLStatus`); the
  `0x0b..` values were `SL_STATUS_ZIGBEE_*`. **Hardware-confirmed (EZSP 14):**
  `stackStatusHandler` reports `0x0015` after `networkInit`.
- `incomingMessageHandler` on EZSP 14 decodes the `sl_zigbee_rx_packet_info_t`
  that replaced last-hop LQI / RSSI / sender / binding / address index. The
  EZSP 13 layout produced sender `0x0000` and an empty payload for every
  message. **Hardware-confirmed (EZSP 14).**
- `messageSentHandler` on EZSP 14 reads the status first, and accepts an
  absent message payload. **Hardware-confirmed (EZSP 14).**
- `exportKey` on EZSP 14 reads status, key, then the echoed context
  (`zigbee-herdsman` `ezspExportKey`); the response gains `context`. Before,
  the status and twelve key bytes were taken as the key. **Hardware-confirmed
  (EZSP 14):** the exported key matched the configured one.
- `SecurityManContext::derived_type` is two bytes (`u16`), making the context
  18 bytes as in `EmberZNet` and `zigbee-herdsman`. Breaking: the field type
  changed.
- `setManufacturerCode` accepts the status `EmberZNet` 8.0.2 sends; the
  response gains `status: Option<SlStatus>`. **Hardware-confirmed (EZSP 14).**
  `clearTransientLinkKeys` accepts one likewise (not yet seen on EZSP 14).
  Breaking: both responses changed from unit structs.

### Added

- `SlStatus::{EMBER_NETWORK_UP, EMBER_NETWORK_DOWN, EMBER_NOT_JOINED}` and
  `is_network_up` / `is_network_down` / `is_not_joined`, matching either
  status width.
- `leaveNetwork` (`0x0020`, options byte from EZSP 14), `setValue` (`0x00ab`,
  **hardware-confirmed on EZSP 13 and 14**), `clearKeyTable` (`0x00b1`),
  `setConcentrator` (`0x0010`) and `setSourceRouteDiscoveryMode` (`0x005a`),
  encoded as `zigbee-herdsman` does.
- `ConfigId::{SUPPORTED_NETWORKS, TRANSIENT_KEY_TIMEOUT_S}`,
  `Decision::MESSAGE_TAG_ONLY_IN_CALLBACK`, `ValueId::{STACK_TOKEN_WRITING,
  EXTENDED_SECURITY_BITMASK, CCA_THRESHOLD, NWK_FRAME_COUNTER,
  TRANSIENT_DEVICE_TIMEOUT}`, `ConcentratorType`, `SourceRouteDiscoveryMode`
  and `ExtendedSecurityBitmask`.
- `FrameId::name` knows every command this crate implements.
- `NodeType` (`EmberNodeType`) for `GetNetworkParametersResponse::node_type`
  and `DeviceUpdate` (`EmberDeviceUpdate`) for the `TrustCenterJoin`
  callback's `device_update`. Breaking: both fields were `u8`. The join
  callback's doc no longer calls `0` an unsecured join: `EmberZNet` names it
  a secured rejoin.

## [0.1.1] — 2026-09-05

No code changes. `0.1.0` recorded a source commit in its `.cargo_vcs_info.json`
that no longer exists: the repository's history was rewritten shortly after
publication to remove an email address that had leaked into commit metadata,
which changed every commit hash. A published version is immutable, so the
provenance of `0.1.0` cannot be corrected in place — this release records a
commit that is actually reachable.

`0.1.0` is left published rather than yanked. It is functionally identical and
nothing depends on it by exact version; yanking would warn every existing
lockfile for a metadata inaccuracy.

### Added

- `Ncp::stack_version`, the NCP firmware's own version number from the
  negotiation exchange. It identifies the firmware build — `0x7440` for
  EmberZNet 7.4.4 — and firmware builds are what differ between reports. It was
  previously only visible in a debug log, which meant answering "which firmware
  was that?" required reproducing the connection.
- `Ncp::poll`, which reads for callbacks without issuing a command.
- `sendUnicast` (`0x0034`), with the `messageSentHandler` confirmation.
  **Hardware-confirmed:** a `genOnOff` command opened and closed a real water
  valve, and the delivery report's destination, APS sequence and tag all match
  the send that produced it.
- Project scaffolding for outside contributions: issue and pull request
  templates, a code of conduct, a security policy, and this changelog.
- Twelve further commands, driven by a real consumer rather than by working
  through the specification: `setManufacturerCode`, `networkState`,
  `formNetwork`, `getNetworkParameters`, `sendBroadcast`, `sendMulticast`,
  `getConfigurationValue`, `setInitialSecurityState`, `clearTransientLinkKeys`,
  `getValue`, `exportKey` and `getNetworkKeyInfo`. These are what
  [`rszigbee`](https://github.com/deatherving/rszigbee) needs to run a
  coordinator, and it now uses this crate as its EZSP transport.
- `--close-join` in the `startup` example, which closes a join window and
  clears the commissioning key. Opening a window without closing it leaves the
  well-known `ZigBeeAlliance09` key valid indefinitely, which is the difference
  between a window and an unlocked door.
- `tests/extending_from_outside.rs`, which defines a command this crate does
  not implement from a *separate* crate and drives it through the runtime.
  `Command` is an ordinary public trait, so a user who needs a command nobody
  has needed yet can write it in their own crate rather than forking or waiting
  for a release — and because that test is an integration test, it can only
  reach what a real dependent can reach. If the public API ever loses a piece
  needed for this, it stops compiling.
- Usage and extensibility examples in the crate documentation and the README,
  both compiled as doctests.
- A `cargo package` job in CI, which builds the crate from only the files that
  would be published. It catches an `exclude` entry that drops something the
  build needs — invisible locally, because the file is still on disk.

### Security

- **Frame logging published key material.** Every EZSP frame is logged at debug
  level, and `CONTRIBUTING.md` asks bug reporters to attach that output. For
  four frames the payload *is* the secret: an `exportKey` response is sixteen
  bytes of network key, and `importTransientKey` and `setInitialSecurityState`
  carry keys outbound. Filing a bug report would have published the reporter's
  network key. Those frames now log their length only, decided from the pending
  command so that a response which fails to parse is redacted too — precisely
  the case whose bytes get pasted into an issue.

  Worth noting how it survived: the key types redact in `Debug` and always did,
  so every test of that passed. The leak was one layer below, in the raw bytes,
  before anything had been decoded into a type that could redact itself.

### Fixed

- **`incomingMessageHandler` decoded its payload from the wrong offset.** Seven
  bytes of radio metadata sit between the APS header and the application
  payload — LQI, RSSI, the sender's short address, a binding index, an address
  index and a length prefix — and all seven were being prepended to the ZCL
  message. Nothing failed: the frame parsed, the payload was non-empty, and its
  first byte was a plausible ZCL frame control value.
- **`messageSentHandler` decoded every field from the wrong offset.** It
  started eleven bytes early, reading the message type as the tag and the low
  byte of the destination address as the status. With a destination of `0x3a41`
  a delivered message was reported as failure status `0x41`.
- Payloads are now taken through their length prefix rather than as the rest of
  the frame, which also drops the source-route-overhead byte some firmware
  appends instead of folding it into the application message.
- A callback arriving with no command outstanding is parsed with the extended
  header rather than whatever format the previous command used.
- A broken documentation link to zigbee-herdsman in the crate root.

### Notes

Both decoder bugs had passing unit tests. The tests asserted against bytes
assembled from the same wrong belief as the decoder, so they confirmed the bug
rather than catching it. Only a real device found them. The captures are now in
`tests/hardware_regression.rs`, and the replacement unit tests assert on
offsets.

## [0.1.0] — unreleased

Initial implementation. Not yet published to crates.io.

- ASH: framing, byte stuffing, CRC-16/CCITT, data randomisation, ACK, NAK,
  retransmission with a bounded window, the reset handshake, duplicate
  suppression, sequence rollover, and recovery after a corrupt frame.
- EZSP: both header formats, version-aware field widths, response and callback
  correlation, and nine commands.
- EZSP versions 13 through 19.
- Four fuzz targets, built and smoke-run in CI.
- Hardware-confirmed on a Sonoff ZBDongle-E (EFR32MG21), EmberZNet 7.4.4,
  EZSP 13: coordinator bringup, a real device joining, and commissioning.

[Unreleased]: https://github.com/deatherving/rsezsp/compare/main...HEAD
[0.1.0]: https://github.com/deatherving/rsezsp/releases/tag/v0.1.0
