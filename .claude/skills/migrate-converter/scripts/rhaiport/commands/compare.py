"""compare: diff a Rhai definition with zigbee-herdsman-converters.

Runs js/hc-definition.js --batch (herdsman-converters, needs NODE_PATH, see hc-setup.sh) and the
`zigbee2mqtt-rs print-definition --batch` (the Rhai script), one process of each per run, each loading its
definitions once; then diffs model / vendor / description, ota, version, exposes and options the way
zigbee2mqtt publishes them in `bridge/devices`, the custom clusters the way it publishes them in
`bridge/definitions`, the zigbee models and white labels the definition matches, the
`(cluster, message type)` pairs of its fromZigbee converters and the keys of its toZigbee ones.
--external compares with a zigbee2mqtt external converter instead of herdsman-converters' own
definitions. Exit code 0 means identical."""

import argparse
import contextlib
import json
import re
import shutil
import subprocess
import sys
import tempfile
from collections.abc import Iterable
from dataclasses import dataclass, field
from functools import cache
from pathlib import Path
from typing import IO

from ..paths import DEVICES, JS, ROOT
from . import command

CHECKED = [
    "model",
    "vendor",
    "description",
    "ota",
    "version",
    "exposes",
    "options",
    "custom clusters",
    "zigbee models",
    "white labels",
    "fromZigbee",
    "toZigbee",
]

# toZigbee converters herdsman's prepareDefinition adds to every definition (hc-definition.js
# leaves them out; the Rhai side lists them)
GENERIC_KEYS = frozenset(
    [
        "scene_store",
        "scene_recall",
        "scene_add",
        "scene_remove",
        "scene_remove_all",
        "scene_rename",
        "read",
        "write",
        "command",
        "reset",
        "zclcommand",
    ]
)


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
    # the zigbee2mqtt external converter (a .js file) defining it, instead of herdsman-converters
    external: Path | None = None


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
            out.append(f"identical: {', '.join(CHECKED)}")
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
    p.add_argument(
        "--external",
        help="compare with this zigbee2mqtt external converter (a .js file, which is run: read it first), "
        "for a device zigbee2mqtt doesn't have",
    )
    p.add_argument("--dir", help="devices directory with the script (default: crates/devices/definitions/)")


@cache
def _herdsman(external: Path | None) -> tuple[subprocess.Popen, IO[str]]:
    """A `hc-definition.js --batch` process: it loads herdsman-converters once (a third of a
    second) and then answers each request on a line of its stdin."""
    errors = tempfile.TemporaryFile("w+")  # noqa: SIM115 (open for the life of the process)
    proc = subprocess.Popen(
        ["node", str(JS / "hc-definition.js"), "--batch", *(["--external", str(external)] if external else [])],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=errors,
        text=True,
    )
    return proc, errors


def _ask(proc: subprocess.Popen, errors: IO[str], request: list[str], what: str) -> dict:
    """One request to a batch process (`hc-definition.js` or `print-definition`): its answer."""
    assert proc.stdin and proc.stdout
    try:
        proc.stdin.write(json.dumps(request) + "\n")
        proc.stdin.flush()
        line = proc.stdout.readline()
    except BrokenPipeError:
        line = ""
    if not line:
        with contextlib.suppress(BrokenPipeError):
            proc.stdin.close()
        errors.seek(0)
        raise CompareError(f"{what} stopped:\n{errors.read()[-3000:]}")
    return json.loads(line)


def hc_definition(model: str, device: Device) -> dict:
    request = [model]
    if device.model_id:
        request += ["--model-id", device.model_id]
    if device.manufacturer:
        request += ["--manufacturer", device.manufacturer]
    if device.sw_build_id:
        request += ["--sw-build-id", device.sw_build_id]
    if device.app_version is not None:
        request += ["--app-version", str(device.app_version)]
    if device.dummy:
        request += ["--dummy"]
    answer = _ask(*_herdsman(device.external), request, "hc-definition.js")
    if "error" in answer:
        raise CompareError(f"hc-definition.js failed:\n{answer['error']}")
    return answer


@cache
def _printer(devices: Path) -> tuple[subprocess.Popen, IO[str]]:
    """A `zigbee2mqtt-rs print-definition --batch` process for the scripts below `devices`: it loads them once
    (seconds) and then answers each request on a line of its stdin."""
    build = subprocess.run(
        ["cargo", "build", "--quiet", "--bin", "zigbee2mqtt-rs", "--message-format=json"],
        capture_output=True,
        text=True,
        cwd=ROOT,
    )
    exe = next(
        (m["executable"] for m in map(json.loads, build.stdout.splitlines()) if m.get("executable")),
        None,
    )
    if build.returncode != 0 or exe is None:
        raise CompareError(f"zigbee2mqtt-rs could not be built:\n{build.stderr[-3000:]}")
    errors = tempfile.TemporaryFile("w+")  # noqa: SIM115 (open for the life of the process)
    proc = subprocess.Popen(
        [exe, "print-definition", "--batch", "--devices", str(devices)],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=errors,
        text=True,
        cwd=ROOT,
    )
    return proc, errors


def rhai_definition(model: str, device: Device, devices: Path) -> dict:
    # --model: found by model when no device matches (fingerprints with endpoints)
    request = [str(device.model_id), "--model", model]
    if device.manufacturer:
        request += ["--manufacturer", device.manufacturer]
    if device.app_version is not None:
        request += ["--app-version", str(device.app_version)]
    if device.sw_build_id is not None:
        request += ["--sw-build-id", device.sw_build_id]
    if device.dummy:
        request += ["--dummy"]
    try:
        result = _ask(*_printer(devices), request, "print-definition")
    except CompareError as e:
        raise CompareError(f"the Rhai definitions could not be loaded:\n{e}") from None
    if "definition" in result:
        return result["definition"]
    raise CompareError(f"the Rhai definition could not be loaded:\n{json.dumps(result)[-3000:]}")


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


def definition_checks(hc: dict, rhai: dict, out: list[str], devices: Path = DEVICES) -> None:
    """What the definition does besides its `bridge/devices` payload: its custom clusters
    (`bridge/definitions`), what it matches, and what its converters take."""
    diff("custom_clusters", hc.get("custom_clusters") or {}, rhai.get("custom_clusters") or {}, out)
    if not hc.get("white_label_of"):
        # a white label compares the base definition's zigbee models and white labels: its own
        # are its fingerprint
        set_diff("zigbee_model", hc.get("zigbee_model") or [], rhai.get("zigbee_model") or [], out)
        white_labels(hc, rhai, out, devices)
    pairs = lambda d, key="from_zigbee": {tuple(p) for p in d.get(key) or []}  # noqa: E731
    # a responder covers herdsman's fromZigbee pairs, but it may also do what herdsman does in
    # configure / onEvent (answer a read): an extra one is no difference
    covered = pairs(rhai) | pairs(rhai, "responders")
    # a port of herdsman's converters that do nothing (`fz.ignore_*`) is no difference either
    ported = pairs(rhai) - (pairs(hc, "from_zigbee_ignored") - pairs(hc))
    set_diff("fromZigbee", pairs(hc), ported | (pairs(hc) & covered), out)
    keys = lambda d: [k for k in d.get("to_zigbee_keys") or [] if k not in GENERIC_KEYS]  # noqa: E731
    set_diff("toZigbee keys", keys(hc), keys(rhai), out)


def set_diff(what: str, hc: Iterable, rhai: Iterable, out: list[str]) -> None:
    """Entries of one side that the other lacks (order and repetition don't matter)."""
    show = lambda xs: ", ".join(sorted(map(str, xs)))  # noqa: E731
    if missing := set(hc) - set(rhai):
        out.append(f"{what}: missing in Rhai: {show(missing)}")
    if extra := set(rhai) - set(hc):
        out.append(f"{what}: only in Rhai: {show(extra)}")


@cache
def script_models(devices: Path) -> frozenset[str]:
    """The models the scripts under `devices` define (a white label may be ported as a script of
    its own, with the white label's fingerprint)."""
    return frozenset(m for f in devices.rglob("*.rhai") for m in _MODEL.findall(f.read_text()))


_MODEL = re.compile(r'^    model: "([^"]+)",', re.M)


def needs_device_details(hc: dict, model_id: str) -> bool:
    """Whether the definition's fingerprints for `model_id` match on more than the device here has
    (a device type, endpoints, dateCode, manufacturerID, ..)."""
    return any(f.get("modelID") == model_id and set(f) - _DEVICE_FIELDS for f in hc.get("fingerprint") or [])


_DEVICE_FIELDS = {"modelID", "manufacturerName", "applicationVersion", "priority"}


@cache
def script_alone(model: str, devices: Path) -> Path | None:
    """A directory holding only the script that defines `model` (with its brand's base modules),
    or None when no script of its own defines it."""
    script = next((f for f in sorted(devices.rglob("*.rhai")) if model in _MODEL.findall(f.read_text())), None)
    if script is None:
        return None
    alone = Path(tempfile.mkdtemp(prefix="rhaiport-alone-"))
    brand = alone / script.parent.name
    brand.mkdir()
    shutil.copy(script, brand / script.name)
    if (base := script.parent / "base").is_dir():
        shutil.copytree(base, brand / "base")
    return alone


def white_labels(hc: dict, rhai: dict, out: list[str], devices: Path = DEVICES) -> None:
    """The white labels, each with the vendor and description it has (the definition's when it
    names none, as zigbee2mqtt fills them in); a model may be listed with several vendors. One
    missing here is fine when a script of its own defines it."""

    def entries(d: dict) -> set[tuple[str, str | None, str | None]]:
        return {
            (w["model"], w.get("vendor") or d.get("vendor"), w.get("description") or d.get("description"))
            for w in d.get("white_label") or []
        }

    hc_wl, rhai_wl = entries(hc), entries(rhai)
    missing, extra = hc_wl - rhai_wl, rhai_wl - hc_wl
    differing = {m for m, *_ in missing} & {m for m, *_ in extra}
    own = script_models(devices)
    show = lambda xs: ", ".join(sorted(xs))  # noqa: E731
    if absent := {m for m, *_ in missing} - differing - own:
        out.append(f"white_label: missing in Rhai: {show(absent)}")
    if added := {m for m, *_ in extra} - differing:
        out.append(f"white_label: only in Rhai: {show(added)}")
    for m in sorted(differing):
        a = sorted((v, d) for model, v, d in missing if model == m)
        b = sorted((v, d) for model, v, d in extra if model == m)
        out.append(f"white_label[{m}]: herdsman (vendor, description) {a} != Rhai {b}")


def claiming_white_label(model_id: str | None, white_labels: list[dict], manufacturer: str | None = None) -> str | None:
    """The white label whose fingerprint the device matches (the fields it names): findByDevice
    gives the device the white label."""
    return next(
        (
            w["model"]
            for w in white_labels
            for f in w.get("fingerprint") or []
            if (f.get("modelID") or f.get("manufacturerName"))
            and f.get("modelID") in (None, model_id)
            and f.get("manufacturerName") in (None, manufacturer)
        ),
        None,
    )


def own_zigbee_models(zigbee_models: list[str], white_labels: list[dict]) -> list[str]:
    """The zigbee models a device matches the definition itself with (no white label claims
    them); all of them when the white labels claim every one."""
    return [m for m in zigbee_models if not claiming_white_label(m, white_labels)] or zigbee_models


def compare(model: str, device: Device, devices: Path = DEVICES, exposes_only: bool = False) -> Comparison:
    hc = hc_definition(model, device)
    fp = (hc.get("fingerprint") or [{}])[0]
    base_fp = (hc.get("base_fingerprint") or [{}])[0]
    model_id = (
        device.model_id
        or (fp.get("modelID") if hc.get("white_label_of") else None)
        or next(iter(own_zigbee_models(hc.get("zigbee_model") or [], hc.get("white_label") or [])), None)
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
    lookup = model
    if not hc.get("white_label_of") and (
        wl := claiming_white_label(model_id, hc.get("white_label") or [], manufacturer)
    ):
        # a white label claims the device (every zigbee model or fingerprint of the definition is
        # one's): it matches the white label, in zigbee2mqtt too
        hc, lookup = hc_definition(wl, device), wl
    # a fingerprint matching on applicationVersion (a higher priority one beating another
    # definition's) needs it on the device
    app_version = device.app_version
    if app_version is None and fp.get("modelID") == model_id:
        app_version = fp.get("applicationVersion")
    rhai_device = Device(model_id, manufacturer, app_version, device.sw_build_id, device.dummy)
    rhai = rhai_definition(lookup, rhai_device, devices)
    if rhai.get("model") != lookup and needs_device_details(hc, model_id) and (alone := script_alone(lookup, devices)):
        # the fingerprint needs a device type or endpoints, which the device here hasn't: another
        # definition with the same modelID matched, so the script is compared on its own
        rhai = rhai_definition(lookup, rhai_device, alone)

    c = Comparison(model, exposes_only=exposes_only)
    for key in [] if exposes_only else ["model", "vendor", "description"]:
        if hc.get(key) != rhai.get(key):
            c.problems.append(f"{key}: herdsman {hc.get(key)!r} != Rhai {rhai.get(key)!r}")
    if not exposes_only and bool(hc.get("ota")) != bool(rhai.get("supports_ota")):
        c.problems.append(f"ota: herdsman {hc.get('ota')!r}, Rhai supports_ota {rhai.get('supports_ota')!r}")
    # herdsman's prepareDefinition gives every definition "0.0.0" unless it has its own
    if not exposes_only and hc.get("version", "0.0.0") != rhai.get("version", "0.0.0"):
        c.problems.append(f"version: herdsman {hc.get('version')!r} != Rhai {rhai.get('version')!r}")
    diff("exposes", hc["exposes"], rhai["exposes"], c.problems)
    diff("options", hc["options"], rhai["options"], c.problems)
    if not exposes_only:
        definition_checks(hc, rhai, c.problems, devices)
    c.notes.append(
        f"{model}: compared with {f'{device.external} on ' if device.external else ''}"
        f"zigbee-herdsman-converters {hc['herdsman_converters']} "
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
    external = Path(a.external).resolve() if a.external else None
    device = Device(a.model_id, a.manufacturer, a.app_version, a.sw_build_id, a.dummy, external)
    try:
        c = compare(a.model, device, Path(a.dir).resolve() if a.dir else DEVICES, a.exposes_only)
    except CompareError as e:
        raise SystemExit(str(e)) from e
    print("\n".join(c.lines()))
    sys.exit(0 if c.identical else 1)
