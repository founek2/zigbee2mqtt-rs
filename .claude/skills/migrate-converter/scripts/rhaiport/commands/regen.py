"""regen: rerun an improved translator over the scripts it generated earlier, keeping hand edits.

A script counts as generated when its header names the herdsman-converters definition it ports
and the translator still translates that model. The translator of REF (default HEAD: the
committed one, before the changes in the working tree) and the current one both write every such
model into OUT/old and OUT/new. Then, per script:

* old output == the file in devices/ and new output differs: nobody touched the script, so it is
  replaced by the new output (with --apply; listed under to_replace without);
* old output != the file: the script was edited by hand. When the new output differs from the
  old one, the change is listed under `review` (a diff of old -> new) to apply by hand;
* the new translator no longer translates a model the old one did: listed under `lost`.

Scripts already equal to the new output count as `unchanged`. Afterwards run
validate-converters and cmp for the replaced models, and the tests."""

import argparse
import difflib
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
from pathlib import Path

from ..dump import by_model, defs_path, load
from ..paths import DEVICES, ROOT, SCRIPTS, script_name
from . import command, report
from .emit import emit

HEADER = "Port of the zigbee-herdsman-converters definition"


def add_parser(sub) -> None:
    p = command(sub, __doc__, run)
    p.add_argument("--out", required=True, help="a scratch directory (emptied)")
    p.add_argument("--since", default="HEAD", help="the git ref of the old translator (default HEAD)")
    p.add_argument("--apply", action="store_true", help="replace the scripts nobody edited")
    p.add_argument("--defs", help="the dump (default $RHAIPORT_DEFS)")


def old_scripts(ref: str) -> Path:
    """The skill's scripts/ of `ref`, next to this one (they find the repository by their path)."""
    dest = SCRIPTS.parent / (".scripts_" + re.sub(r"\W", "_", ref))
    shutil.rmtree(dest, ignore_errors=True)
    tree = f"{ref}:{SCRIPTS.relative_to(ROOT).as_posix()}"
    blob = subprocess.run(["git", "archive", "--format=tar", tree], cwd=ROOT, capture_output=True, check=True).stdout
    with tarfile.open(fileobj=io.BytesIO(blob)) as tar:
        tar.extractall(dest, filter="data")
    return dest


def run_old(scripts: Path, models_file: Path, out: Path, defs: Path) -> set[str]:
    """The models the translator of an old scripts/ translates, written into `out`: rhaiport, or
    the emit.py it replaced."""
    out.mkdir(parents=True)
    if (scripts / "rhaiport").is_dir():
        cmd = [
            sys.executable,
            "-m",
            "rhaiport",
            "emit",
            "--models-file",
            str(models_file),
            "--defs",
            str(defs),
            "--out",
            str(out),
        ]
        env = {}
    else:
        cmd = [sys.executable, str(scripts / "tuya" / "emit.py"), "--models-file", str(models_file)]
        env = {"TUYA_DEFS": str(defs), "TUYA_OUT": str(out)}
    r = subprocess.run(cmd, cwd=scripts, env={**os.environ, **env}, capture_output=True, text=True)
    if r.returncode != 0:
        raise SystemExit(r.stderr)
    return set(json.loads(r.stdout)["ok"])


def generated_scripts(known: set[str]) -> dict[str, Path]:
    """The scripts under devices/ with the translator's header, by model."""
    scripts = {}
    for path in sorted(DEVICES.glob("*/*.rhai")):
        src = path.read_text()
        if HEADER in src:
            for model in re.findall(r'^    model: "([^"]+)"', src, re.M):
                if model in known:
                    scripts[model] = path
    return scripts


def run(a: argparse.Namespace) -> None:
    out = Path(a.out).resolve()
    defs_file = defs_path(a.defs)
    defs = by_model(load(defs_file))
    scripts = generated_scripts(set(defs))
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir(parents=True)
    models_file = out / "models.txt"
    models_file.write_text("\n".join(scripts) + "\n")

    old = old_scripts(a.since)
    try:
        old_ok = run_old(old, models_file, out / "old", defs_file)
    finally:
        shutil.rmtree(old, ignore_errors=True)
    new_ok = set(emit([defs[m] for m in scripts], out / "new")["ok"])

    replaced = "replaced" if a.apply else "to_replace"
    result: dict = {
        replaced: [],
        "review": {},
        "lost": sorted(old_ok - new_ok),
        "unchanged": 0,
        "hand_ported": len(scripts) - len(old_ok),
    }
    for model in sorted(old_ok & new_ok):
        before = (out / "old" / script_name(model)).read_text()
        after = (out / "new" / script_name(model)).read_text()
        current = scripts[model].read_text()
        rel = str(scripts[model].relative_to(ROOT))
        if before == after or current == after:
            result["unchanged"] += 1
        elif current == before:
            result[replaced].append(rel)
            if a.apply:
                scripts[model].write_text(after)
        else:
            diff = difflib.unified_diff(before.splitlines(), after.splitlines(), "old emit", "new emit", lineterm="")
            result["review"][rel] = "\n".join(diff)
    report(result)
