"""batch: emit, validate and compare many definitions at once; copy only the identical ones.

Each model goes through the same steps as a hand port:

1. emit translates it into OUT/<brand>/ (skipped with the reason when something isn't translatable);
2. validate-converters loads every emitted script (failures are reported and dropped);
3. cmp diffs it against herdsman-converters.

--apply copies the scripts that compare identical to devices/<brand>/ (never overwriting a
script). Everything else stays in OUT for a look. Prints a JSON report."""

import argparse
import re
import shutil
import subprocess
from pathlib import Path

from ..dump import by_model, defs_path, load
from ..errors import Unsupported
from ..paths import DEVICES, ROOT, brand_folder
from ..translate import translate
from . import command, read_models, report
from .cmp import compare_model
from .emit import write


def add_parser(sub) -> None:
    p = command(sub, __doc__, run)
    p.add_argument("models_file", help="one model per line (e.g. `node js/coverage.js --missing | cut -f2`)")
    p.add_argument("--out", required=True, help="a scratch directory (its scripts are deleted first)")
    p.add_argument("--apply", action="store_true", help="copy the identical scripts to devices/")
    p.add_argument("--defs", help="the dump (default $RHAIPORT_DEFS)")


def scratch(out: Path) -> None:
    """Empties `out` of scripts: never devices/ (where --apply copies to)."""
    if out.is_relative_to(DEVICES) or DEVICES.is_relative_to(out):
        raise SystemExit(f"--out {out}: a scratch directory outside {DEVICES}, not containing it")
    out.mkdir(parents=True, exist_ok=True)
    for f in out.rglob("*.rhai"):
        f.unlink()


def validate(out: Path) -> dict[str, list[str]]:
    """validate-converters over `out`: {failed script: errors}."""
    r = subprocess.run(
        ["cargo", "run", "-q", "--bin", "validate-converters", "--", str(out)], cwd=ROOT, capture_output=True, text=True
    )
    invalid: dict[str, list[str]] = {}
    current = None
    # `ok   <path> [MODEL, ..]` / `FAIL <path>` + indented errors
    for line in r.stdout.splitlines():
        m = re.match(r"(ok|FAIL)\s+(\S+)", line)
        if m:
            current = m.group(2) if m.group(1) == "FAIL" else None
            if current:
                invalid[current] = []
        elif current and line.strip():
            invalid[current].append(line.strip())
    return invalid


def run(a: argparse.Namespace) -> None:
    defs = by_model(load(defs_path(a.defs)))
    out = Path(a.out).resolve()
    scratch(out)
    models = read_models(a.models_file)
    missing = [m for m in models if m not in defs]
    if missing:
        raise SystemExit(f"not in the dump: {', '.join(missing)}")
    skipped, files = [], {}
    for m in models:
        try:
            # into <out>/<brand>/ as under devices/, so `import "local";` finds the vendor's base module
            script = translate(defs[m])
            files[m] = write(script, out / brand_folder(script.vendor)).relative_to(out)
        except Unsupported as e:
            skipped.append((m, str(e)))

    invalid = validate(out)
    for path in invalid:
        Path(path).unlink()
    files = {m: f for m, f in files.items() if (out / f).exists()}

    results = [compare_model(defs[m], out) for m in files]
    copied, exists = [], []
    if a.apply:
        for r in results:
            if r.status != "identical":
                continue
            target = DEVICES / files[r.model]
            if target.exists():
                exists.append(str(target.relative_to(ROOT)))
                continue
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(out / files[r.model], target)
            copied.append(str(target.relative_to(ROOT)))
    report(
        {
            "skipped": skipped,
            "invalid": invalid,
            "different": {r.model: r.detail.strip() for r in results if r.status == "different"},
            "identical": sorted(r.model for r in results if r.status == "identical"),
            "uncompared": sorted(r.model for r in results if r.status == "uncompared"),
            "copied": copied,
            "exists": exists,
        }
    )
