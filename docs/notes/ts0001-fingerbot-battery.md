# TS0001_fingerbot on firmware 1.3.3: where is the battery?

Status: **open**, observation running since 2026-12-08. Come back to it around 2027-01.

## Problem

The Tuya Fingerbot Plus `TS0001_fingerbot` (`_TZ3210_7vgttna6`, firmware `1.3.3`, genBasic
`appVersion` 115) always reports `battery: 1`, even with a new CR2 cell. zigbee2mqtt shows the
same 1 %, so it is not a zigbee2mqtt-rs bug (zigbee2mqtt issues
[#33793](https://github.com/Koenkk/zigbee2mqtt/issues/33793) and
[#32600](https://github.com/Koenkk/zigbee2mqtt/issues/32600)). On firmware 1.2.2 the same
definition reports a plausible 100 %.

Our devices (both firmware 1.3.3):

| Friendly name | IEEE |
|---|---|
| Zaluzie - vychod | `0xa4c138287a35a27d` |
| Zaluzie - sever | `0xa4c1383ca69b5707` |

## What the device sends

At power-up or rejoin it sends every datapoint, one per frame, with Tuya command 0x05
(`commandActiveStatusReportAlt`). Outside power-up, DP 105 comes about every 8 h (#33793).

Values of `Zaluzie - vychod` after re-pairing with a new battery (2026-12-08 16:28 UTC):

| DP | Type | Value | herdsman-converters mapping |
|---|---|---|---|
| 101 | enum | 0 | `mode` (click) |
| 102 | value | 85 | `lower` |
| 103 | value | 0 | `delay` |
| 104 | enum | 1 | `reverse` (ON) |
| 105 | value | **1** | `battery` |
| 106 | value | 0 | `upper` |
| 107 | bool | true | `touch` |
| 108 | bool | false | not mapped |
| 111 | value | **70** | not mapped |
| 117 | bool | false | not mapped |
| 119 | value | 10 | not mapped |
| 121 | bool | true | not mapped |
| 122 | value | **100** | not mapped |

The reporter of #33793 (also 1.3.3) saw DP 105 = 1, DP 111 = 50 and DP 121 = true. They did not
list DP 122.

## Hypotheses

1. **DP 122 is the battery percentage.** This is the most likely one: it read 100 with a fresh cell.
   It's a single reading, and nobody has documented DP 122.
2. **DP 111 is the battery percentage.** It read 70 here and 50 for the #33793 reporter, on
   batteries of unknown age. It could just as well be a setting.
3. **DP 105 is a battery flag** (1 = OK, 0 = empty), not a percentage. One #33793 commenter saw
   only 1 or 0 ("DEAD").

## What zigbee2mqtt-rs does now

* `devices/tuya/ts0001_fingerbot.rhai`: on firmware `1.3.3`, DP 105 is published and exposed as
  `battery_low` (`0` → `true`, `1` → `false`) instead of `battery` (hypothesis 3). Other firmware
  keeps herdsman's `battery`. This is a deliberate difference from zigbee2mqtt, noted in
  `docs/devices.md`.
* DPs 108, 111, 117, 119, 121 and 122 are not mapped. They only show up in the debug log as
  `Datapoint N not defined for 'Some("_TZ3210_7vgttna6")' with value V`.

## What to collect

Note DP 111 and DP 122 every week or two, with the date. They appear in the debug log at
power-up / rejoin, so a re-pair or a battery pull gets fresh values:

```bash
docker compose logs zigbee2mqtt | grep -E "Datapoint (111|122) not defined|dp\": Number\((105|111|122)\)"
```

| Date | Device | DP 105 | DP 111 | DP 122 | Notes |
|---|---|---|---|---|---|
| 2026-12-08 | Zaluzie - vychod | 1 | 70 | 100 | new CR2 battery, after re-pair |

**How to decide:** the datapoint that falls slowly as the battery drains is the percentage. A
value that stays put (or changes only when a setting changes in the UI) isn't.

## Next step once confirmed

Map the confirmed DP as `battery` for firmware 1.3.3 in `ts0001_fingerbot.rhai`, and keep or
drop the `battery_low` from DP 105. Then report the finding in zigbee2mqtt #33793, so
herdsman-converters can fix it upstream.
