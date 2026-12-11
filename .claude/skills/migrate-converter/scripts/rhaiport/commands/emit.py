"""emit: translate definitions and write their scripts.

Writes devices/<brand>/<model>.rhai (or into --out, flat: a scratch directory for a dry run) and
prints {"ok": [models written], "skipped": [[model, reason]]}."""

import argparse
from pathlib import Path

from ..dump import Definition, by_model, defs_path, load
from ..errors import Unsupported
from ..paths import DEVICES, brand_folder
from ..translate import Script, translate
from . import command, out_dir, read_models, report


def add_parser(sub) -> None:
    p = command(sub, __doc__, run)
    p.add_argument("models", nargs="*", help="models to translate")
    p.add_argument("--models-file", help="one model per line")
    p.add_argument(
        "--kind", help="every definition of a kind (switch, light, cover, climate, lock, fan, sensor, other)"
    )
    p.add_argument("--dp", action="store_true", help="with --kind: the ones built on Tuya datapoints")
    p.add_argument("--defs", help="the dump (default $RHAIPORT_DEFS)")
    p.add_argument("--out", help="write here instead of devices/<brand>/ (default $RHAIPORT_OUT)")


def write(script: Script, out: Path | None) -> Path:
    """The script under devices/<brand>/, or flat in `out`."""
    folder = out if out else DEVICES / brand_folder(script.vendor)
    folder.mkdir(parents=True, exist_ok=True)
    path = folder / script.name
    path.write_text(script.text)
    return path


def emit(defs: list[Definition], out: Path | None) -> dict:
    ok, skipped = [], []
    for d in defs:
        try:
            write(translate(d), out)
            ok.append(d["model"])
        except Unsupported as e:
            skipped.append((d["model"], str(e)))
    return {"ok": ok, "skipped": skipped}


def run(a: argparse.Namespace) -> None:
    defs = by_model(load(defs_path(a.defs)))
    if a.kind:
        models = [m for m, d in defs.items() if d["kind"] == a.kind and d["dp"] == a.dp]
    elif a.models_file:
        models = read_models(a.models_file)
    else:
        models = a.models
    missing = [m for m in models if m not in defs]
    if missing:
        raise SystemExit(f"not in the dump: {', '.join(missing)}")
    report(emit([defs[m] for m in models], out_dir(a.out)))
