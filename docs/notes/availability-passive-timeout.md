# Availability: what a passive device's timeout publishes

Status: **resolved** on 2027-01-01 (hardening plan F14): zigbee2mqtt 2.14.4's `resetTimer` is
`setTimeout(this.publishAvailability.bind(this, device, true), ..)`, as assumed below, and
`on_timeout` in `crates/app/src/availability/mod.rs` now logs the last seen line without forcing
the publish (test `a_passive_device_already_offline_isnt_published_again`). Found on 2026-12-09
while moving availability to `app/availability/` (migration step 7.2).

## Problem

A passive (battery) device's timer fires `availability.passive.timeout` minutes + 1 s after
its last message. In zigbee2mqtt-rs it then publishes with **force on** and **no "last seen"
log line**: `Tracker::on_timeout`, `TimeoutKind::Offline` in
[src/app/availability/mod.rs](../../src/app/availability/mod.rs) (before the move,
`this.publish(id, false, true)` in `services/availability.rs`).

As remembered (not checked against the source), zigbee2mqtt's
`lib/extension/availability.ts` `resetTimer` does the opposite:

```ts
this.timers[device.ieeeAddr] = setTimeout(async () => {
    await this.publishAvailability(device, true);
}, timeout + 1000);
```

The signature is `publishAvailability(entity, logLastSeen, forcePublish = false, skipGroups =
false)`, so: log line on, force off.

## Effect

* zigbee2mqtt-rs publishes `<name>/availability` `{"state":"offline"}` again when it is already
  offline (a repeated retained message, and the groups republished with force), and doesn't
  log `Passive device '<name>' was last seen '<n>' hours ago.`
* Nothing else differs: a device that was online goes offline in both.

## To do

1. Check `resetTimer` in zigbee2mqtt 2.14.3's `lib/extension/availability.ts`.
2. If it is as above, use `Publish { log_last_seen: true, ..Publish::default() }` in
   `on_timeout`, and pin it in `app/availability/tests.rs`: a passive device already offline
   emits nothing when its timer fires again.
