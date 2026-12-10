#!/usr/bin/env python3
"""Every translator blocker of each definition not ported yet (emit.py stops at the first one).

    TUYA_DEFS=all_defs.json python3 blockers.py > blockers.json   # needs NODE_PATH like emit.py

A definition is ported when a script under devices/ has it as its `model`. Each converter, extend,
datapoint table and configure body is translated on its own, so one run lists all of a definition's
blockers; a definition whose parts all translate gets the first blocker of the whole definition.
Output: {model: {file, vendor, kind, blockers: [...]}}. classify.py groups it into batches.
"""
import copy
import glob
import json
import os
import re
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import emit  # noqa: E402
from emit import Unsupported  # noqa: E402


def short(s):
    return re.sub(r"\{.*", "{...}", str(s))[:80]


def ported_models():
    models = set()
    for f in glob.glob(os.path.join(emit.ROOT, "devices", "**", "*.rhai"), recursive=True):
        models |= set(re.findall(r'^    model: "([^"]+)",', open(f).read(), re.M))
    return models


def expose_one(x):
    try:
        emit.expose(x)
    except (ValueError, KeyError, SystemExit) as err:
        raise Unsupported(f"expose {err}") from err


def blockers(d):
    out = []
    # the translators look at the whole definition (custom cluster commands used elsewhere)
    emit.CURRENT.clear()
    emit.CURRENT.update(d)

    def attempt(label, f):
        try:
            f()
        except Unsupported as e:
            out.append(short(e))
        except Exception as e:  # noqa: BLE001 - a translator bug is a blocker too
            out.append(f"{label} crash {type(e).__name__}")

    if d.get("on_event"):
        out.append("onEvent")
    for n in d["from_zigbee"]:
        if n != "tuya.fz.datapoints":
            attempt("fz", lambda n=n: emit.conv(n, emit.FZ))
    for n in d["to_zigbee"]:
        if n != "tuya.tz.datapoints":
            attempt("tz", lambda n=n: emit.conv(n, emit.TZ))
    for e in d["extend"]:
        attempt("extend", lambda e=e: emit.extend(copy.deepcopy(e)))
    meta = d.get("meta") or {}
    if "tuyaDatapoints" in meta:
        attempt("dp", lambda: emit.tuya_datapoints(meta["tuyaDatapoints"], meta.get("tuyaSendCommand")))
    if d.get("configure"):
        attempt("configure", lambda: emit.configure(d["configure"]))
    # a list of exposes (a function, dynamic exposes, is a blocker of its own)
    lists = [d.get(k) for k in ("exposes", "options")]
    for x in [x for l in lists if isinstance(l, list) for x in l]:
        attempt("expose", lambda x=x: expose_one(x))
    if not out:
        attempt("emit", lambda: emit.emit(copy.deepcopy(d)))
    return sorted(set(out))


def main():
    # emit() writes the scripts it translates: into a scratch directory, never devices/
    os.environ["TUYA_OUT"] = tempfile.mkdtemp(prefix="blockers-")
    have = ported_models()
    res = {}
    for d in json.load(open(emit.DEFS)):
        if d["model"] in have or d["model"] in res:
            continue
        res[d["model"]] = {"file": d["file"], "vendor": d["vendor"], "kind": d.get("kind"), "blockers": blockers(d)}
    json.dump(res, sys.stdout, indent=0)


if __name__ == "__main__":
    main()
