"""The commands: lookup, dump, coverage, compare (`python3 -m zhaport --help`)."""

from __future__ import annotations

import argparse
import json
import sys
from collections import defaultdict
from typing import Any

from . import compare, herdsman, zha
from .sources import DEFINITIONS, SourceError, herdsman_match, origin_of, ours, registry, script_of, zcl_ids


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(prog="zhaport", description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    p = sub.add_parser("lookup", help="the ZHA quirk of a device, and whether zigbee2mqtt / zigbee2mqtt-rs have it")
    p.add_argument("query", help="model ID or manufacturer name (exact), or part of one, of a label or a file")
    p.add_argument("--json", action="store_true")
    p = sub.add_parser("dump", help="what a quirk defines: devices, clusters, datapoints, entities")
    p.add_argument("query")
    p.add_argument("--json", action="store_true", help="the registry entries as dumped")
    p = sub.add_parser("coverage", help="the devices only ZHA has, and whether zigbee2mqtt-rs has them")
    p.add_argument("--json", action="store_true")
    p = sub.add_parser("compare", help="ZHA's features next to zigbee2mqtt's (or our script's)")
    p.add_argument("query")
    p.add_argument("--manufacturer", help="of the entry's devices, the one to look up (default: the first)")
    p.add_argument(
        "--ours", action="store_true", help="compare with our Rhai script even when zigbee2mqtt has the device"
    )
    args = parser.parse_args(argv)
    try:
        return {"lookup": lookup, "dump": dump, "coverage": coverage, "compare": compare_cmd}[args.command](args)
    except SourceError as e:
        print(e, file=sys.stderr)
        return 2


def entries_or_fail(query: str) -> list[dict[str, Any]]:
    found = zha.find(query)
    if not found:
        raise SourceError(f"no ZHA quirk for '{query}' (zha-quirks {registry()['versions']['zha-quirks']})")
    return found


def lookup(args: argparse.Namespace) -> int:
    found = entries_or_fail(args.query)
    pairs = [p for e in found for p in zha.pairs_of(e)]
    theirs = herdsman_match(pairs)
    mine = ours(pairs)
    result = []
    i = 0
    for e in found:
        devices = []
        for pair in zha.pairs_of(e):
            z2m, ours_def = theirs[i], mine[i]
            i += 1
            model = ours_def["model"] if ours_def else None
            devices.append(
                {
                    "manufacturer": pair[0],
                    "model_id": pair[1],
                    "zigbee2mqtt": z2m,
                    "ours": {"model": model, "script": rel(script_of(model)), "origin": origin_of(model)}
                    if model
                    else None,
                }
            )
        result.append({"at": e["at"], "label": e["label"], "kind": zha.kind_of(e), "devices": devices})
    rules = [r for e in found for r in platform_rules(zha.pairs_of(e), e)]
    if args.json:
        print(json.dumps({"entries": result, "platform_rules": rules}, indent=2, ensure_ascii=False))
        return 0
    for r in result:
        print(f"{r['label']}  ({r['kind']}, {r['at']})")
        for d in r["devices"]:
            print(f"  {d['manufacturer']} / {d['model_id']}")
            z = d["zigbee2mqtt"]
            print(f"    zigbee2mqtt:    {describe_z2m(z)}")
            o = d["ours"]
            print(f"    zigbee2mqtt-rs: {describe_ours(o)}")
            print(f"    next:           {next_step(z, o)}")
    for rule in rules:
        platform = rule["platform"].get("value") if isinstance(rule["platform"], dict) else rule["platform"]
        name = rule["class"].rsplit(".", 1)[-1]
        print(f"ZHA's own entity for it: {name} ({platform}, attribute {rule['attribute_name']}, {rule['at']})")
    return 0


def describe_z2m(z: dict[str, Any] | None) -> str:
    if not z:
        return "no definition"
    wl = f", white label of {z['white_label_of']}" if z.get("white_label_of") else ""
    typ = f"; its fingerprint needs a {z['type']}" if z.get("type") else ""
    return f"{z['model']} ({z['vendor']}{wl}{typ})"


def describe_ours(o: dict[str, Any] | None) -> str:
    if not o:
        return "no script (a definition would be generated)"
    origin = f", origin: {', '.join(o['origin'])}" if o.get("origin") else ""
    return f"{o['model']} in {o['script']}{origin}"


def next_step(z: dict[str, Any] | None, o: dict[str, Any] | None) -> str:
    if z and not o:
        return f"port zigbee2mqtt's {z['model']} (migrate-converter skill); `compare` shows what ZHA does differently"
    if z and o:
        if "zigbee2mqtt" not in o.get("origin", []):
            return f"zigbee2mqtt has it now: switch to its {z['model']} (own-definitions.md, section 4)"
        return "done; `compare` shows what ZHA does differently"
    if o:
        return "ported; `compare` checks the script against the quirk"
    return "port the quirk (this skill, SKILL.md section 3)"


def platform_rules(pairs: list[zha.Pair], entry: dict[str, Any]) -> list[dict[str, Any]]:
    """ZHA's entities (not in a quirk) for these devices: a rule naming the model, or naming
    only the manufacturer when the entry is known to put the rule's cluster on the device.
    ZHA's internal helpers (`virtual`) are left out."""
    models = {m for _, m in pairs}
    manufacturers = {mf for mf, _ in pairs}
    clusters = zha.clusters_of(entry)
    out = []
    for r in registry()["platform_rules"]:
        platform = r.get("platform") or {}
        if (platform.get("value") if isinstance(platform, dict) else platform) == "virtual":
            continue
        if r["manufacturers"] and not manufacturers & set(r["manufacturers"]):
            continue
        if r["models"] and not models & set(r["models"]):
            continue
        if not r["models"] and r["cluster_id"] not in clusters:
            continue
        out.append(r)
    return out


def rel(path: Any) -> str | None:
    if path is None:
        return None
    return str(path.relative_to(DEFINITIONS.parents[2]))


def dump(args: argparse.Namespace) -> int:
    found = entries_or_fail(args.query)
    if args.json:
        print(json.dumps(found, indent=2, ensure_ascii=False))
        return 0
    for e in found:
        print(f"## {e['label']}  ({zha.kind_of(e)}, {e['at']})")
        print("Devices: " + ", ".join(f"{mf} / {m}" for mf, m in zha.pairs_of(e)))
        if e.get("filters"):
            print("Filters: " + ", ".join(f"{f['name']} ({f['at']})" for f in e["filters"]))
        for t in e["transforms"]:
            print_transform(t)
        for dp, mappings in sorted(zha.datapoints(e).items()):
            print(
                f"dp {dp}: "
                + "; ".join(
                    f"{m['ep_attribute']}.{m['attribute_name']} {zha.converter_text([m], None)}" for m in mappings
                )
            )
        for f in zha.features(e):
            if f.kind != "mapped":
                print(f"entity {compare.key_text(f.key)}: {compare.feature_text(f)} — {f.detail}")
        triggers = (e.get("quirk") or {}).get("device_automation_triggers") or {}
        for trigger, data in triggers.items():
            print(f"trigger {trigger}: {data}")
        print()
    return 0


def print_transform(t: dict[str, Any]) -> None:
    op = t["op"]
    if op == "ReplaceZigpyDevice":
        if "replacement" in t:
            print(f"v1 device {t['device_class']} ({t['at']})")
            for ep, e in t["replacement"].get("endpoints", {}).items():
                ins = ", ".join(cluster_text(c) for c in e.get("input_clusters", []))
                outs = ", ".join(cluster_text(c) for c in e.get("output_clusters", []))
                print(f"  endpoint {ep}: in [{ins}] out [{outs}]")
        return
    c = t.get("cluster")
    where = f" endpoint {t.get('endpoint_id')}" if t.get("endpoint_id") is not None else ""
    if isinstance(c, dict):
        print(f"{op}{where}: {cluster_text(c)}")
        for a in c.get("attributes") or []:
            mc = f" manufacturer {a['manufacturer_code']:#06x}" if isinstance(a.get("manufacturer_code"), int) else ""
            specific = " (manufacturer specific)" if a["manufacturer_specific"] else ""
            print(f"    attribute 0x{a['id']:04x} {a['name']}: {a['type']}{specific}{mc}")
        for kind in ("server_commands", "client_commands"):
            for cmd in c.get(kind) or []:
                print(f"    {kind[:-9]} command 0x{cmd['id']:02x} {cmd['name']}")
    else:
        print(f"{op}{where}: {json.dumps({k: v for k, v in t.items() if k != 'op'}, ensure_ascii=False)[:200]}")


def cluster_text(c: dict[str, Any]) -> str:
    text = f"0x{c['id']:04x}"
    if c.get("custom"):
        text += f" {c['class'].rsplit('.', 1)[-1]} ({c.get('at')})"
    return text


def coverage(args: argparse.Namespace) -> int:
    pairs = sorted({p for e in zha.entries() for p in zha.pairs_of(e)}, key=str)
    theirs = herdsman_match(pairs)
    only_zha = [(p, i) for i, p in enumerate(pairs) if theirs[i] is None]
    mine = ours([p for p, _ in only_zha])
    by_file: dict[str, list[dict[str, Any]]] = defaultdict(list)
    at_of = {p: e["at"] for e in zha.entries() for p in zha.pairs_of(e)}
    ported = 0
    for (pair, _), o in zip(only_zha, mine, strict=True):
        if o:
            ported += 1
            continue
        by_file[(at_of[pair] or "?").split(":")[0]].append({"manufacturer": pair[0], "model_id": pair[1]})
    summary = {
        "zha_devices": len(pairs),
        "in_zigbee2mqtt": len(pairs) - len(only_zha),
        "only_zha": len(only_zha),
        "only_zha_ported": ported,
        "missing": dict(sorted(by_file.items())),
    }
    if args.json:
        print(json.dumps(summary, indent=2, ensure_ascii=False))
        return 0
    print(
        f"ZHA quirks apply to {summary['zha_devices']} devices: {summary['in_zigbee2mqtt']} zigbee2mqtt has "
        f"(port those from it), {summary['only_zha']} only ZHA has, {ported} of them ported."
    )
    for file, devices in summary["missing"].items():
        print(f"  {file}: " + ", ".join(f"{d['manufacturer']} / {d['model_id']}" for d in devices))
    return 0


def compare_cmd(args: argparse.Namespace) -> int:
    found = entries_or_fail(args.query)
    entry = found[0]
    pairs = zha.pairs_of(entry)
    pair = next((p for p in pairs if p[0] == args.manufacturer), pairs[0]) if args.manufacturer else pairs[0]
    if len(found) > 1:
        print(f"{len(found)} quirks match; comparing {entry['at']} (narrow the query for another)\n", file=sys.stderr)
    z2m = herdsman_match([pair])[0]
    features = zha.features(entry) + zha.rule_features(entry, platform_rules([pair], entry))
    print(f"ZHA: {entry['label']} ({zha.kind_of(entry)}, {entry['at']}), device {pair[0]} / {pair[1]}")
    if z2m and not args.ours:
        d = herdsman.definition(z2m.get("white_label_of") or z2m["model"])
        if d is None:
            raise SourceError(f"dump.js has no definition {z2m['model']}")
        other, unmapped = herdsman.features(d, zcl_ids())
        print(f"zigbee2mqtt: {z2m['model']} ({d['file']})\n")
        print(compare.render(compare.join(features, other), "zigbee2mqtt"))
        if unmapped:
            print(f"\nzigbee2mqtt also uses (not mapped to attributes, check by hand): {', '.join(unmapped)}")
    else:
        mine = ours([pair])[0]
        if mine is None:
            print("zigbee2mqtt and zigbee2mqtt-rs have no definition: only ZHA's side\n")
            print(compare.render(compare.join(features, []), "zigbee2mqtt-rs"))
            return 0
        script = script_of(mine["model"])
        if script is None:
            raise SourceError(f"no script defines {mine['model']}")
        other = compare.script_features(script, mine)
        compare.match_by_name(features, other)
        print(f"zigbee2mqtt-rs: {mine['model']} ({rel(script)}); ZCL entities are matched by name\n")
        print(compare.render(compare.join(features, other), "zigbee2mqtt-rs"))
    if zha.kind_of(entry) == "v1 quirk":
        print("\nA v1 quirk: what it changes is Python in its custom clusters (`dump` lists them).")
    if entry.get("filters") or entry.get("firmware_version_min") or entry.get("firmware_version_max"):
        print("\nThe quirk applies only when its filters or firmware versions match (see `dump`).")
    return 0
