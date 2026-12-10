#!/usr/bin/env python3
"""Compares a ported Rhai definition with zigbee-herdsman-converters.

    compare.py <model> [--model-id ID] [--manufacturer NAME] [--app-version N] [--dummy] [--dir DEVICES_DIR]

Runs hc-definition.js (herdsman-converters, needs NODE_PATH, see hc-setup.sh) and the
`print-definition` binary (the Rhai script), then diffs model / vendor / description,
exposes and options the way zigbee2mqtt publishes them in `bridge/devices`. Exit code 0 = identical.
"""
import argparse
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))


def hc_definition(model, model_id, manufacturer, sw_build_id=None, app_version=None, dummy=False):
    cmd = ["node", os.path.join(HERE, "hc-definition.js"), model]
    if model_id:
        cmd += ["--model-id", model_id]
    if manufacturer:
        cmd += ["--manufacturer", manufacturer]
    if sw_build_id:
        cmd += ["--sw-build-id", sw_build_id]
    if app_version is not None:
        cmd += ["--app-version", str(app_version)]
    if dummy:
        cmd += ["--dummy"]
    out = subprocess.run(cmd, capture_output=True, text=True)
    if out.returncode != 0:
        sys.exit(f"hc-definition.js failed:\n{out.stderr}")
    return json.loads(out.stdout)


def rhai_definition(model, model_id, manufacturer, devices_dir, app_version=None, sw_build_id=None, dummy=False):
    # --model: found by model when no device matches (fingerprints with endpoints); the scripts
    # are read from the devices directory (default: devices/ of this repository)
    root = os.path.abspath(os.path.join(HERE, "..", "..", "..", ".."))
    devices = os.path.abspath(devices_dir) if devices_dir else os.path.join(root, "devices")
    cmd = ["cargo", "run", "--quiet", "--bin", "print-definition", "--",
           model_id, "--model", model, "--devices", devices]
    if manufacturer:
        cmd += ["--manufacturer", manufacturer]
    if app_version is not None:
        cmd += ["--app-version", str(app_version)]
    if sw_build_id is not None:
        cmd += ["--sw-build-id", sw_build_id]
    if dummy:
        cmd += ["--dummy"]
    out = subprocess.run(cmd, capture_output=True, text=True, cwd=root)
    for line in out.stdout.splitlines():
        result = json.loads(line)
        if "definition" in result:
            return result["definition"]
    sys.exit(f"the Rhai definition could not be loaded:\n{out.stdout[-3000:]}\n{out.stderr[-3000:]}")


def diff(path, a, b, out):
    """Collects differences between herdsman (a) and Rhai (b)."""
    if isinstance(a, dict) and isinstance(b, dict):
        for k in sorted(set(a) | set(b)):
            if k not in b:
                out.append(f"{path}.{k}: missing in Rhai (herdsman: {json.dumps(a[k], ensure_ascii=False)})")
            elif k not in a:
                out.append(f"{path}.{k}: only in Rhai ({json.dumps(b[k], ensure_ascii=False)})")
            else:
                diff(f"{path}.{k}", a[k], b[k], out)
    elif isinstance(a, list) and isinstance(b, list):
        names = lambda l: [x.get("name") or x.get("type") if isinstance(x, dict) else x for x in l]
        if len(a) != len(b):
            out.append(f"{path}: {len(a)} entries in herdsman {names(a)}, {len(b)} in Rhai {names(b)}")
        for i, (x, y) in enumerate(zip(a, b)):
            label = x.get("name") or x.get("type") if isinstance(x, dict) else i
            diff(f"{path}[{label}]", x, y, out)
    elif a != b and not (isinstance(a, (int, float)) and isinstance(b, (int, float)) and float(a) == float(b)):
        out.append(f"{path}: herdsman {json.dumps(a, ensure_ascii=False)} != Rhai {json.dumps(b, ensure_ascii=False)}")


def main():
    p = argparse.ArgumentParser()
    p.add_argument("model")
    p.add_argument("--model-id")
    p.add_argument("--manufacturer")
    p.add_argument("--app-version", type=int, help="applicationVersion of the device (fingerprints matching on it)")
    p.add_argument("--sw-build-id", help="softwareBuildID of the device (fingerprints matching on it, exposes depending on it)")
    p.add_argument("--dummy", action="store_true",
                   help="exposes for zigbee2mqtt's dummy device (bridge/definitions) when they are a function")
    p.add_argument("--exposes-only", action="store_true",
                   help="compare only exposes and options (another device of the definition, maybe a white label's)")
    p.add_argument("--dir", help="devices directory with the script (default: devices/)")
    a = p.parse_args()

    hc = hc_definition(a.model, a.model_id, a.manufacturer, a.sw_build_id, a.app_version, a.dummy)
    fp = (hc.get("fingerprint") or [{}])[0]
    base_fp = (hc.get("base_fingerprint") or [{}])[0]
    model_id = (
        a.model_id
        or (fp.get("modelID") if hc.get("white_label_of") else None)
        or (hc.get("zigbee_model") or [None])[0]
        or fp.get("modelID")
        or (hc.get("base_zigbee_model") or [None])[0]
        or base_fp.get("modelID")
    )
    # a fingerprint's manufacturer only belongs to its own modelID: CK-BL702-ROUTER-01(7018) matched
    # by its zigbee model must not get the manufacturer of a white label fingerprint
    manufacturer = a.manufacturer or next(
        (f["manufacturerName"] for f in (fp, base_fp)
         if f.get("manufacturerName") and f.get("modelID") in (None, model_id)), None)
    if not model_id:
        sys.exit("no modelID known for this definition, pass --model-id")
    rhai = rhai_definition(a.model, model_id, manufacturer, a.dir, a.app_version, a.sw_build_id, a.dummy)

    problems = []
    for key in [] if a.exposes_only else ["model", "vendor", "description"]:
        if hc.get(key) != rhai.get(key):
            problems.append(f"{key}: herdsman {hc.get(key)!r} != Rhai {rhai.get(key)!r}")
    if not a.exposes_only and bool(hc.get("ota")) != bool(rhai.get("supports_ota")):
        problems.append(f"ota: herdsman {hc.get('ota')!r}, Rhai supports_ota {rhai.get('supports_ota')!r}")
    diff("exposes", hc["exposes"], rhai["exposes"], problems)
    diff("options", hc["options"], rhai["options"], problems)
    print(f"{a.model}: compared with zigbee-herdsman-converters {hc['herdsman_converters']} (device modelID {model_id!r}, manufacturer {manufacturer!r})")
    if hc.get("exposes_are_dynamic") and a.dummy:
        print("note: herdsman exposes are a function of the device; compared for the dummy device")
    elif hc.get("exposes_are_dynamic"):
        firmware = f"firmware {a.sw_build_id!r}" if a.sw_build_id else "firmware"
        print(f"note: herdsman exposes are a function of the device; compared for a device without endpoints / {firmware}")
    if problems:
        print(f"{len(problems)} difference(s):")
        for x in problems:
            print("  - " + x)
        sys.exit(1)
    print("identical: exposes, options" if a.exposes_only else "identical: model, vendor, description, ota, exposes, options")


if __name__ == "__main__":
    main()
