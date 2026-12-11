"""The subcommands of `python3 -m rhaiport` (one module each: `add_parser` and `run`)."""

import argparse
import json
import os
import sys
from pathlib import Path

OUT_ENV = "RHAIPORT_OUT"


def report(value) -> None:
    """A command's JSON report on stdout."""
    json.dump(value, sys.stdout, indent=1)
    sys.stdout.write("\n")


def out_dir(given: str | None) -> Path | None:
    """The directory written instead of devices/: `--out`, else $RHAIPORT_OUT."""
    path = given or os.environ.get(OUT_ENV)
    return Path(path).resolve() if path else None


def read_models(path: str) -> list[str]:
    """One model per line (models may contain spaces), e.g. `node js/coverage.js --missing | cut -f2`."""
    with open(path) as f:
        return [line.strip() for line in f if line.strip()]


def command(sub, doc: str, run) -> argparse.ArgumentParser:
    """The parser of a command whose module docstring starts `<name>: <summary>`."""
    name, _, summary = doc.splitlines()[0].partition(": ")
    p = sub.add_parser(name, help=summary, description=doc, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.set_defaults(run=run)
    return p
