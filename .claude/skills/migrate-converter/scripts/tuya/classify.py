#!/usr/bin/env python3
"""Groups blockers.py's output into porting batches by effort.

    python3 classify.py blockers.json

Each blocker gets a tier by prefix: S (a translator mapping or a small native piece), M (one
native extend unlocking a group), H (per-device work). Update the tables when a building block
lands, so the next run shows what is left. Prints the definitions by their hardest blocker, the
batches one building block unblocks, unclassified blockers and per-vendor batches.
"""
import collections
import json
import sys

SMALL=[ # translator mapping or a small native piece
 ('tuya.fz.on_off_action','converter tuya.fz.on_off_action'),
 ('thermostat mapping','extend m.thermostat'),
 ('light meta omitOptional','meta [\'omitOptionalLevelAndColorParams\']'),
 ('tuya value converters','value converter basic.lookup'),('tuya value converters','value converter thermostatSystemModeAndPresetMap'),
 ('tuya value converters','value converter threshold'),('tuya value converters','value converter inverse'),
 ('skipDefaultResponse','extend m.skipDefaultResponse'),('pm25','extend m.pm25'),('commandsScenes','extend m.commandsScenes'),
 ('IAS converters','converter fz.ias_'),('tuyaLedIndicator','extend tuya.tuyaLedIndicator'),
 ('window detection expose','expose switch features'),
 ('electricityMeter metering','electricityMeter cluster metering'),('electricityMeter args','electricityMeter value'),
 ('electricityMeter args','m.electricityMeter'),
 ('status change notification','converter fz.command_status_change_notification_action'),
 ('battery tz','converter tz.battery_percentage_remaining'),
 ('reporting None','reporting None'),('iasZoneAlarm zoneStatusReporting','m.iasZoneAlarm zoneStatusReporting'),
 ('vendor custom clusters','extend develco.addCustomCluster'),('vendor custom clusters','extend legrand.addLegrandDevicesCluster'),
 ('vendor custom clusters','extend lumi.addManuSpecificLumiCluster'),
 ('small m.* extends','extend m.forceDeviceType'),('small m.* extends','extend m.writeTimeDaily'),('small m.* extends','extend m.ignoreClusterReport'),
 ('small m.* extends','extend m.linkQuality'),
 ('legacy fz/tz','converter fz.level_config'),('legacy fz/tz','converter fz.occupancy_timeout'),('legacy fz/tz','converter tz.TYZB01_on_off'),
 ('legacy fz/tz','converter tz.metering_power'),('legacy fz/tz','converter tz.electrical_measurement_power'),
 ('legacy fz/tz','converter tz.thermostat_'),('legacy fz/tz','converter fz.hvac_user_interface'),
 ('fingerprint fields','fingerprint ['),
]
MEDIUM=[
 ('IKEA light','MUTATED m.light'),('IKEA/vendor UNKNOWN extend','extend UNKNOWN'),
 ('siren / warning','extend m.iasWarning'),('siren / warning','converter tz.warning'),
 ('fan','converter fz.fan'),('fan','converter tz.fan'),
 ('custom cluster commands','custom cluster commands'),('cover via brightness','converter fz.cover_position_via_brightness'),
 ('cover via brightness','converter tz.cover_via_brightness'),
 ('legacy tuya switch','converter legacy.fz.tuya_switch'),('legacy tuya switch','converter legacy.tz.tuya_switch'),
 ('legacy tuya air quality','converter legacy.fz.tuya_air_quality'),
 ('weekly schedule','converter fz.thermostat_weekly_schedule'),('weekly schedule','converter tz.thermostat_weekly_schedule'),
 ('onEvent','onEvent'),('MUTATED m.onOff','extend MUTATED'),
 ('IAS panel / arm','extend m.ias'),('IAS panel / arm','converter fz.command_arm'),
]
HIGH=[('locks','extend m.lock'),('locks','meta [\'pinCodeCount\']'),('locks','converter fz.lock'),('locks','converter tz.lock'),
      ('local converters','local converter'),('inline value converters','value converter function'),('exposes function','exposes function')]
def cls(b):
    for tier, table in (("S", SMALL), ("M", MEDIUM), ("H", HIGH)):
        for name, prefix in table:
            if b.startswith(prefix):
                return tier, name
    return "H", "other: " + b[:50]


def main():
    r = json.load(open(sys.argv[1]))
    tiers = collections.Counter()
    batches = collections.defaultdict(set)
    other = collections.Counter()
    for m, v in r.items():
        cs = [cls(b) for b in v["blockers"]]
        tiers[max((c[0] for c in cs), key="SMH".index) if cs else "-"] += 1
        if cs and len({c[1] for c in cs}) == 1:
            batches[cs[0]].add(m)
        other.update(n for _, n in cs if n.startswith("other"))
    print("definitions by hardest blocker (- = translates now):", dict(tiers))
    print("\nbatches where one building block unblocks the definition:")
    for (t, n), ms in sorted(batches.items(), key=lambda kv: ("SMH".index(kv[0][0]), -len(kv[1]))):
        if len(ms) >= 3:
            print(f"  [{t}] {n}: {len(ms)}")
    print("\nunclassified blockers:", other.most_common(25))
    print("\nvendor batches (only small blockers or the vendor's own code):")
    files = collections.Counter(v["file"] for v in r.values())
    for f, total in files.most_common(40):
        stem = f[:-3].split("_")[0]
        ok = [m for m, v in r.items() if v["file"] == f
              and all(cls(b)[0] == "S" or stem in b.lower() for b in v["blockers"])]
        pieces = collections.Counter(b[:55] for m in ok for b in r[m]["blockers"] if stem in b.lower())
        if pieces and len(ok) >= 4:
            print(f"  {f}: {len(ok)}/{total} need {len(pieces)} vendor pieces: {[k for k, _ in pieces.most_common(6)]}")


if __name__ == "__main__":
    main()
