# Rehearsing an Ember handover in the simulator

This experiment asks whether a host can resume a saved network without
falling back to commissioning. It adds no CLI flag or physical adapter path.
The test entry point takes a simulator. It cannot target a serial port or
a network address.

## Run the Rust cases

From the workspace root with the locked dependencies already cached, run

```sh
cargo nextest run --locked --offline -p zigbee2mqtt-rs-adapter rehearsal
```

The simulator models EZSP 14 and a synthetic EmberZNet 8.0.2 build 397
response. The fixture opts into two saved network records, an application
key slot query and an endpoint flags response for the classic driver. It
does not execute vendor firmware. Other simulators keep their defaults.

The tests compare the expected identity, network parameters, keys and
counter floor before requesting network initialisation. They exercise
missing or invalid backups, a blank NCP, mismatches between the saved and
configured network, and an occupied last key slot despite an empty export.
Only an explicit empty response for every slot is accepted. After a
successful resume, the tests check the network again and require the
network frame counter to advance.

## Optional classic driver round trip

The ignored test needs Linux with network namespaces, iproute2, GNU
timeout, Node.js and zigbee-herdsman 10.0.4. Set NODE_PATH to an absolute
node_modules directory containing that version. Use a disposable environment
with permission to create a network namespace. No hardware, real backups,
broker or user configuration are needed.

```sh
umask 077
export TMPDIR="$(mktemp -d)"
unshare -n sh -ec '
  ip link set lo up
  cargo test --locked --offline -p zigbee2mqtt-rs-adapter --lib ember_herdsman_roundtrip -- --ignored
'
```

The classic driver joins a synthetic plug and saves its database and backup.
Rust resumes the simulated network, turns the plug on and reads it back.
Classic then resumes, checks the plug is on, turns it off and checks again.
The test compares membership, key table, bindings, reporting and counter
movement. The fixture only uses loopback and refuses other network interfaces.

## What remains open

Even opening a real ASH session can reset the NCP before its identity is
known. This experiment cannot establish the physical token layout, persistence
across power loss, child retention, populated key tables or APS counter
continuity. An empty backup is insufficient evidence for any of those.
Physical rollback remains unverified. Any hardware validation needs an
isolated spare with a disposable network.
