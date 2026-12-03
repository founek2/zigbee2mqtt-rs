"""Compares the device discovery dump of zigbee2mqtt-rs with zigbee2mqtt's (devices.js output).

Usage: python3 compare.py <dump.json> <z2m.json>
Prints the topics only one side has and every differing key, then a summary line.
"""
import json, sys
ours_dump = json.load(open(sys.argv[1]))
z2m = json.load(open(sys.argv[2]))
ours = dict(ours_dump["bridge"])
for d in ours_dump["devices"]:
    ours.update(d["messages"])
only_z2m = sorted(set(z2m) - set(ours))
only_ours = sorted(set(ours) - set(z2m))
print("only zigbee2mqtt:", only_z2m)
print("only ours:", only_ours)
diffs = 0
for t in sorted(set(ours) & set(z2m)):
    a, b = ours[t], z2m[t]
    if a != b:
        diffs += 1
        keys = set(a) | set(b)
        print(f"\n{t}")
        for k in sorted(keys):
            if a.get(k, "<missing>") != b.get(k, "<missing>"):
                print(f"  {k}:\n    ours: {json.dumps(a.get(k, '<missing>'))}\n    z2m:  {json.dumps(b.get(k, '<missing>'))}")
print(f"\n{len(set(ours) & set(z2m))} common topics, {diffs} differ")
