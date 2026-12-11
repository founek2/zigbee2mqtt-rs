"""blockers: every translator blocker of each definition not ported yet.

translate stops at the first one; here each converter, extend, datapoint table, configure body and
expose is translated on its own, so one run lists all of a definition's blockers. A definition
whose parts all translate gets the first blocker of the whole definition. A definition is ported
when a script under devices/ has it as its `model`. Prints {model: {file, vendor, kind,
blockers}}; classify groups it into batches."""

import argparse
import json
import re
import sys
from collections.abc import Callable
from functools import partial

from ..dump import Definition, defs_path, load
from ..errors import Unsupported
from ..paths import DEVICES
from ..translate import converters, translate
from ..translate.configure import configure
from ..translate.context import translating
from ..translate.datapoints import tuya_datapoints
from ..translate.exposes import expose
from ..translate.extends import extend
from . import command


def add_parser(sub) -> None:
    p = command(sub, __doc__, run)
    p.add_argument("--defs", help="the dump (default $RHAIPORT_DEFS)")


def short(s: object) -> str:
    return re.sub(r"\{.*", "{...}", str(s))[:80]


def ported_models() -> set[str]:
    models: set[str] = set()
    for f in DEVICES.rglob("*.rhai"):
        models |= set(re.findall(r'^    model: "([^"]+)",', f.read_text(), re.M))
    return models


def expose_one(x: dict) -> None:
    try:
        expose(x)
    except (ValueError, KeyError) as err:
        raise Unsupported(f"expose {err}") from err


def blockers(d: Definition) -> list[str]:
    out: list[str] = []

    def attempt(label: str, f: Callable[[], object]) -> None:
        try:
            f()
        except Unsupported as e:
            out.append(short(e))
        except Exception as e:
            out.append(f"{label} crash {type(e).__name__}")

    # the translators look at the whole definition (custom clusters, the device file)
    with translating(d):
        if d.get("on_event"):
            out.append("onEvent")
        for n in d["from_zigbee"]:
            if n != "tuya.fz.datapoints":
                attempt("fz", partial(converters.from_zigbee, n))
        for n in d["to_zigbee"]:
            if n != "tuya.tz.datapoints":
                attempt("tz", partial(converters.to_zigbee, n))
        for e in d["extend"]:
            attempt("extend", partial(extend, e))
        meta = d.get("meta") or {}
        if "tuyaDatapoints" in meta:
            attempt("dp", lambda: tuya_datapoints(meta["tuyaDatapoints"], meta.get("tuyaSendCommand")))
        if d.get("configure"):
            attempt("configure", lambda: configure(d["configure"]))
        # a list of exposes (a function, dynamic exposes, is a blocker of its own)
        lists = [d.get(k) for k in ("exposes", "options")]
        for x in [x for entries in lists if isinstance(entries, list) for x in entries]:
            attempt("expose", partial(expose_one, x))
    if not out:
        attempt("emit", lambda: translate(d))
    return sorted(set(out))


def run(a: argparse.Namespace) -> None:
    have = ported_models()
    res: dict[str, dict] = {}
    for d in load(defs_path(a.defs)):
        if d["model"] in have or d["model"] in res:
            continue
        res[d["model"]] = {"file": d["file"], "vendor": d["vendor"], "kind": d.get("kind"), "blockers": blockers(d)}
    json.dump(res, sys.stdout, indent=0)
