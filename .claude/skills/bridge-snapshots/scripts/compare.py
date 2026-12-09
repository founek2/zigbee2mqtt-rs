#!/usr/bin/env python3
"""Lists where zigbee2mqtt-rs's bridge payloads differ from zigbee2mqtt's, by JSON path.

Usage: compare.py <dump dir> <fixtures dir> [info|devices|groups|definitions ...]
The dump dir is the one the Rust test wrote with Z2M_BRIDGE_DUMP (ours_<name>.json)."""
import json
import sys


def walk(path, ours, theirs, out):
    if isinstance(ours, dict) and isinstance(theirs, dict):
        for k in sorted(set(ours) | set(theirs)):
            p = f"{path}.{k}"
            if k not in theirs:
                out.append(f"only ours    {p} = {json.dumps(ours[k])[:120]}")
            elif k not in ours:
                out.append(f"only z2m     {p} = {json.dumps(theirs[k])[:120]}")
            else:
                walk(p, ours[k], theirs[k], out)
    elif isinstance(ours, list) and isinstance(theirs, list) and len(ours) == len(theirs):
        for i, (a, b) in enumerate(zip(ours, theirs)):
            walk(f"{path}[{i}]", a, b, out)
    elif ours != theirs or type(ours) is not type(theirs):
        out.append(f"differs      {path}: ours {json.dumps(ours)[:100]} z2m {json.dumps(theirs)[:100]}")


dump, fixtures, *names = sys.argv[1:]
for name in names or ["info", "devices", "groups", "definitions"]:
    ours = json.load(open(f"{dump}/ours_{name}.json"))
    theirs = json.load(open(f"{fixtures}/{name}.json"))
    if name == "devices":
        # by device, not by position
        ours = {d["ieee_address"]: d for d in ours}
        theirs = {d["ieee_address"]: d for d in theirs}
    out = []
    walk(name, ours, theirs, out)
    print(f"--- bridge/{name}: {len(out)} difference(s)")
    print("\n".join(out))
