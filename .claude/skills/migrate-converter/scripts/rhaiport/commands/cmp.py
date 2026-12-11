"""cmp: compare scripts of many models with herdsman, each for a device that tells it apart.

The device: a fingerprint whose manufacturer is no white label's and no other script's, else the
first zigbee model. A definition with an exposes function is also compared for every other device
it matches and the dummy device (exposes only). Prints `MODEL: identical`, `MODEL: WL-ONLY` (no
fingerprint compare can stand for: white labels only), or `== MODEL` and the differences."""

import argparse
import re
from collections.abc import Iterator
from dataclasses import dataclass
from functools import cache
from pathlib import Path

from ..dump import Definition, by_model, defs_path, load
from ..errors import Unsupported
from ..paths import DEVICES
from ..translate import exposes_fn
from . import command
from .compare import CompareError, Comparison, Device, compare


@dataclass(frozen=True)
class Result:
    model: str
    status: str  # identical / different / uncompared
    detail: str = ""

    def text(self) -> str:
        if self.status == "identical":
            return f"{self.model}: identical"
        if self.status == "uncompared":
            return f"{self.model}: WL-ONLY"
        return f"== {self.model}\n{self.detail}"


def add_parser(sub) -> None:
    p = command(sub, __doc__, run)
    p.add_argument("models", nargs="+")
    p.add_argument("--defs", help="the dump (default $RHAIPORT_DEFS)")
    p.add_argument("--dir", help="compare the scripts of this directory instead of devices/")


@cache
def _script_manufacturers() -> list[tuple[str, frozenset[str]]]:
    """(models, manufacturer names) of each script under devices/ outside devices/tuya/."""
    out = []
    for f in sorted(DEVICES.glob("*/*.rhai")):
        if f.parent.name == "tuya":
            continue
        src = f.read_text()
        out.append((src, frozenset(re.findall(r'manufacturer_name: "([^"]+)"', src))))
    return out


def device_for(d: Definition) -> Device | None:
    """The device to compare `d` for; None when only white labels' fingerprints name one."""
    wl = {f.get("manufacturerName") for w in d["white_label"] for f in (w.get("fingerprint") or [])}
    own_model = re.compile(r'^    model: "' + re.escape(d["model"]) + r'",', re.M)
    other: set[str] = set()
    for src, names in _script_manufacturers():
        if not own_model.search(src):
            other |= names
    own = [
        f
        for f in d["fingerprint"]
        if f.get("modelID") and not f.get("endpoints") and f.get("manufacturerName") not in wl
    ]
    # a manufacturer other scripts also name (with other modelIDs) is still fine as a last resort
    candidates = [f for f in own if f.get("manufacturerName") not in other] or own
    if not candidates and not d["zigbee_model"]:
        # fingerprints with endpoints only: compare finds the script by its model
        candidates = [f for f in d["fingerprint"] if f.get("modelID") and f.get("manufacturerName") not in wl]
    elif not candidates:
        return Device(d["zigbee_model"][0])
    if not candidates:
        return None
    f = candidates[0]
    return Device(f["modelID"], f.get("manufacturerName") or None, sw_build_id=f.get("softwareBuildID") or None)


def variants(d: Definition) -> Iterator[Device]:
    """The other devices of an exposes function (exposes_fn.compare_args)."""
    if not isinstance(d["exposes"], dict):
        return
    for args in exposes_fn.compare_args(d):
        values = dict(zip(args[::2], args[1::2], strict=False))
        yield Device(
            values.get("--model-id"),
            values.get("--manufacturer"),
            int(values["--app-version"]) if "--app-version" in values else None,
            dummy="--dummy" in args,
        )


def _detail(c: Comparison | str) -> str:
    lines = c.lines() if isinstance(c, Comparison) else c.splitlines()
    return "\n".join(lines[-8:])


def compare_model(d: Definition, devices: Path = DEVICES) -> Result:
    m = d["model"]
    device = device_for(d)
    if device is None:
        return Result(m, "uncompared")
    try:
        c = compare(m, device, devices)
        if not c.identical:
            return Result(m, "different", _detail(c))
        for v in variants(d):
            c = compare(m, v, devices, exposes_only=True)
            if not c.identical:
                args = " ".join(x for x in (v.model_id, v.manufacturer) if x)
                return Result(m, "different", f"variant {args}{' --dummy' if v.dummy else ''}:\n{_detail(c)}")
    except (CompareError, Unsupported) as e:
        return Result(m, "different", _detail(str(e)))
    return Result(m, "identical")


def run(a: argparse.Namespace) -> None:
    defs = by_model(load(defs_path(a.defs)))
    devices = Path(a.dir).resolve() if a.dir else DEVICES
    for m in a.models:
        print(compare_model(defs[m], devices).text(), flush=True)
