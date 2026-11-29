# Vendored dependencies

Used through `[patch.crates-io]` in the top-level `Cargo.toml`.

## rsezsp 0.1.1 (MIT, https://github.com/deatherving/rsezsp)

rsezsp 0.1.1 plus EZSP 14 (EmberZNet 8.x) fixes and the EZSP commands zigbee2mqtt-rs needs.
The changes are written as upstream contributions, following the crate's `CONTRIBUTING.md`:
herdsman references, version applicability and hardware status in each doc comment, byte-level
tests, and captured frames in `tests/hardware_regression_ezsp14.rs`. `CHANGELOG.md` under
"Unreleased" lists them all. In short:

* **Fixed for EZSP 14:**
  * `incomingMessageHandler` and `messageSentHandler` field layouts;
  * `exportKey` field order (and the 18-byte security manager context);
  * the `setManufacturerCode` / `clearTransientLinkKeys` status;
  * the `NETWORK_UP` / `NETWORK_DOWN` / `NOT_JOINED` status values.
* **Added:**
  * commands `leaveNetwork`, `setValue`, `clearKeyTable`, `setConcentrator` and
    `setSourceRouteDiscoveryMode`;
  * named config / decision / value ids, and the concentrator type, route discovery mode and
    extended security bitmask types.

What stays in zigbee2mqtt-rs (`src/adapter/ezsp/`) is out of rsezsp's scope ("who decides"):
* which values to set;
* treating some failures as non-fatal (herdsman `emberSetEzspValue`);
* waiting for a stack status;
* the startup sequence.

Remove this copy and the patch once upstream has these changes.
