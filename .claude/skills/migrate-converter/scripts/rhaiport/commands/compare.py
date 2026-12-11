"""compare: diff a Rhai definition with zigbee-herdsman-converters.

Runs js/hc-definition.js (herdsman-converters, needs NODE_PATH, see hc-setup.sh) and the
`print-definition` binary (the Rhai script), then diffs model / vendor / description, ota,
exposes and options the way zigbee2mqtt publishes them in `bridge/devices`. Exit code 0 means
identical."""

import argparse
import json
import subprocess
import sys
from dataclasses import dataclass, field
from pathlib import Path

from ..paths import DEVICES, JS, ROOT
from . import command


class CompareError(Exception):
    """One side could not be loaded."""


@dataclass(frozen=True)
class Device:
    """The device both sides are asked about; None fields are left to the definition."""

    model_id: str | None = None
    manufacturer: str | None = None
    app_version: int | None = None
    sw_build_id: str | None = None
    dummy: bool = False


@dataclass
class Comparison:
    model: str
    notes: list[str] = field(default_factory=list)
    problems: list[str] = field(default_factory=list)
    exposes_only: bool = False

    @property
    def identical(self) -> bool:
        return not self.problems

    def lines(self) -> list[str]:
        out = list(self.notes)
        if self.problems:
            out.append(f"{len(self.problems)} difference(s):")
            out += ["  - " + x for x in self.problems]
        elif self.exposes_only:
            out.append("identical: exposes, options")
        else:
            out.append("identical: model, vendor, description, ota, exposes, options")
        return out


def add_parser(sub) -> None:
    p = command(sub, __doc__, run)
    p.add_argument("model")
    p.add_argument("--model-id")
    p.add_argument("--manufacturer")
    p.add_argument("--app-version", type=int, help="applicationVersion of the device (fingerprints matching on it)")
    p.add_argument(
        "--sw-build-id", help="softwareBuildID of the device (fingerprints matching on it, exposes depending on it)"
    )
    p.add_argument(
        "--dummy",
        action="store_true",
        help="exposes for zigbee2mqtt's dummy device (bridge/definitions) when they are a function",
    )
    p.add_argument(
        "--exposes-only",
        action="store_true",
        help="compare only exposes and options (another device of the definition, maybe a white label's)",
    )
    p.add_argument("--dir", help="devices directory with the script (default: devices/)")


def hc_definition(model: str, device: Device) -> dict:
    cmd = ["node", str(JS / "hc-definition.js"), model]
    if device.model_id:
        cmd += ["--model-id", device.model_id]
    if device.manufacturer:
        cmd += ["--manufacturer", device.manufacturer]
    if device.sw_build_id:
        cmd += ["--sw-build-id", device.sw_build_id]
    if device.app_version is not None:
        cmd += ["--app-version", str(device.app_version)]
    if device.dummy:
        cmd += ["--dummy"]
    out = subprocess.run(cmd, capture_output=True, text=True)
    if out.returncode != 0:
        raise CompareError(f"hc-definition.js failed:\n{out.stderr}")
    return json.loads(out.stdout)


def rhai_definition(model: str, device: Device, devices: Path) -> dict:
    # --model: found by model when no device matches (fingerprints with endpoints)
    cmd = [
        "cargo",
        "run",
        "--quiet",
        "--bin",
        "print-definition",
        "--",
        str(device.model_id),
        "--model",
        model,
        "--devices",
        str(devices),
    ]
    if device.manufacturer:
        cmd += ["--manufacturer", device.manufacturer]
    if device.app_version is not None:
        cmd += ["--app-version", str(device.app_version)]
    if device.sw_build_id is not None:
        cmd += ["--sw-build-id", device.sw_build_id]
    if device.dummy:
        cmd += ["--dummy"]
    out = subprocess.run(cmd, capture_output=True, text=True, cwd=ROOT)
    for line in out.stdout.splitlines():
        result = json.loads(line)
        if "definition" in result:
            return result["definition"]
    raise CompareError(f"the Rhai definition could not be loaded:\n{out.stdout[-3000:]}\n{out.stderr[-3000:]}")


def diff(path: str, a, b, out: list[str]) -> None:
    """Collects differences between herdsman (a) and Rhai (b)."""
    dump = lambda v: json.dumps(v, ensure_ascii=False)  # noqa: E731
    if isinstance(a, dict) and isinstance(b, dict):
        for k in sorted(set(a) | set(b)):
            if k not in b:
                out.append(f"{path}.{k}: missing in Rhai (herdsman: {dump(a[k])})")
            elif k not in a:
                out.append(f"{path}.{k}: only in Rhai ({dump(b[k])})")
            else:
                diff(f"{path}.{k}", a[k], b[k], out)
    elif isinstance(a, list) and isinstance(b, list):

        def names(entries):
            return [x.get("name") or x.get("type") if isinstance(x, dict) else x for x in entries]

        if len(a) != len(b):
            out.append(f"{path}: {len(a)} entries in herdsman {names(a)}, {len(b)} in Rhai {names(b)}")
        for i, (x, y) in enumerate(zip(a, b, strict=False)):
            label = x.get("name") or x.get("type") if isinstance(x, dict) else i
            diff(f"{path}[{label}]", x, y, out)
    elif a != b and not (isinstance(a, (int, float)) and isinstance(b, (int, float)) and float(a) == float(b)):
        out.append(f"{path}: herdsman {dump(a)} != Rhai {dump(b)}")


def compare(model: str, device: Device, devices: Path = DEVICES, exposes_only: bool = False) -> Comparison:
    hc = hc_definition(model, device)
    fp = (hc.get("fingerprint") or [{}])[0]
    base_fp = (hc.get("base_fingerprint") or [{}])[0]
    model_id = (
        device.model_id
        or (fp.get("modelID") if hc.get("white_label_of") else None)
        or (hc.get("zigbee_model") or [None])[0]
        or fp.get("modelID")
        or (hc.get("base_zigbee_model") or [None])[0]
        or base_fp.get("modelID")
    )
    # a fingerprint's manufacturer only belongs to its own modelID: CK-BL702-ROUTER-01(7018) matched
    # by its zigbee model must not get the manufacturer of a white label fingerprint
    manufacturer = device.manufacturer or next(
        (
            f["manufacturerName"]
            for f in (fp, base_fp)
            if f.get("manufacturerName") and f.get("modelID") in (None, model_id)
        ),
        None,
    )
    if not model_id:
        raise CompareError("no modelID known for this definition, pass --model-id")
    rhai = rhai_definition(
        model, Device(model_id, manufacturer, device.app_version, device.sw_build_id, device.dummy), devices
    )

    c = Comparison(model, exposes_only=exposes_only)
    for key in [] if exposes_only else ["model", "vendor", "description"]:
        if hc.get(key) != rhai.get(key):
            c.problems.append(f"{key}: herdsman {hc.get(key)!r} != Rhai {rhai.get(key)!r}")
    if not exposes_only and bool(hc.get("ota")) != bool(rhai.get("supports_ota")):
        c.problems.append(f"ota: herdsman {hc.get('ota')!r}, Rhai supports_ota {rhai.get('supports_ota')!r}")
    diff("exposes", hc["exposes"], rhai["exposes"], c.problems)
    diff("options", hc["options"], rhai["options"], c.problems)
    c.notes.append(
        f"{model}: compared with zigbee-herdsman-converters {hc['herdsman_converters']} "
        f"(device modelID {model_id!r}, manufacturer {manufacturer!r})"
    )
    if hc.get("exposes_are_dynamic") and device.dummy:
        c.notes.append("note: herdsman exposes are a function of the device; compared for the dummy device")
    elif hc.get("exposes_are_dynamic"):
        firmware = f"firmware {device.sw_build_id!r}" if device.sw_build_id else "firmware"
        c.notes.append(
            f"note: herdsman exposes are a function of the device; compared for a device without endpoints / {firmware}"
        )
    return c


def run(a: argparse.Namespace) -> None:
    device = Device(a.model_id, a.manufacturer, a.app_version, a.sw_build_id, a.dummy)
    try:
        c = compare(a.model, device, Path(a.dir).resolve() if a.dir else DEVICES, a.exposes_only)
    except CompareError as e:
        raise SystemExit(str(e)) from e
    print("\n".join(c.lines()))
    sys.exit(0 if c.identical else 1)
