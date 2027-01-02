"""Where the data comes from: ZHA's registry (dumped in the zha-quirks environment, cached),
zigbee-herdsman-converters (node, NODE_PATH from the migrate-converter skill's hc-setup.sh) and
the Rhai definitions (`zigbee2mqtt-rs print-definition --batch`)."""

from __future__ import annotations

import json
import os
import re
import subprocess
from functools import cache
from pathlib import Path
from typing import Any

SCRIPTS = Path(__file__).resolve().parents[1]
ROOT = SCRIPTS.parents[3]
MIGRATE = ROOT / ".claude/skills/migrate-converter/scripts"
DEFINITIONS = ROOT / "crates/devices/definitions"


class SourceError(Exception):
    """A source that could not be read (setup, build or a helper failed)."""


def run(cmd: list[str], *, stdin: str | None = None, env: dict[str, str] | None = None, cwd: Path | None = None) -> str:
    proc = subprocess.run(
        cmd, input=stdin, capture_output=True, text=True, env={**os.environ, **(env or {})}, cwd=cwd, check=False
    )
    if proc.returncode != 0:
        raise SourceError(f"{' '.join(cmd[:3])} failed:\n{proc.stderr[-3000:]}")
    return proc.stdout


@cache
def zha_python() -> str:
    """The Python of the zha-quirks environment (made by zha-setup.sh)."""
    return run([str(SCRIPTS / "zha-setup.sh")]).strip()


def cache_dir() -> Path:
    base = Path(os.environ.get("XDG_CACHE_HOME", Path.home() / ".cache"))
    return base / "zigbee2mqtt-rs"


@cache
def registry() -> dict[str, Any]:
    """ZHA's registry as dump_registry.py writes it, cached next to the environment; a changed
    dump_registry.py or zha-quirks version dumps it again. ZHA_REGISTRY names a file to read
    instead (the tests' fixture)."""
    override = os.environ.get("ZHA_REGISTRY")
    if override:
        return json.loads(Path(override).read_text())
    python = zha_python()
    dumper = SCRIPTS / "dump_registry.py"
    stamp = f"{dumper.stat().st_mtime_ns}"
    cached = Path(python).parents[2] / "registry.json"
    stamp_file = cached.with_suffix(".stamp")
    if cached.exists() and stamp_file.exists() and stamp_file.read_text() == stamp:
        return json.loads(cached.read_text())
    text = run([python, "-I", str(dumper)])
    cached.write_text(text)
    stamp_file.write_text(stamp)
    return json.loads(text)


def node_path() -> str:
    path = os.environ.get("NODE_PATH")
    if path:
        return path
    return run([str(MIGRATE / "hc-setup.sh")]).strip()


def herdsman_match(pairs: list[tuple[str | None, str | None]]) -> list[dict[str, Any] | None]:
    """The zigbee2mqtt definition `findByDevice` picks for each (manufacturer, model) pair."""
    if not pairs:
        return []
    text = run(
        ["node", str(SCRIPTS / "js/match.js")],
        stdin=json.dumps([list(p) for p in pairs]),
        env={"NODE_PATH": node_path()},
    )
    return json.loads(text)


@cache
def herdsman_dump() -> list[dict[str, Any]]:
    """Every herdsman-converters definition as the migrate-converter skill's dump.js records it
    (extend calls with their arguments, Tuya datapoints, converter names)."""
    text = run(
        ["node", str(MIGRATE / "js/dump.js")], env={"NODE_PATH": node_path(), "DUMP_FILES": "all"}, cwd=MIGRATE / "js"
    )
    return json.loads(text)


@cache
def zcl_ids() -> dict[str, Any]:
    """zigbee-herdsman's clusters by name: `{name: {id, attributes: {name: id}}}`."""
    return json.loads(run(["node", str(SCRIPTS / "js/zcl-ids.js")], env={"NODE_PATH": node_path()}))


@cache
def _zigbee2mqtt_rs() -> str:
    out = run(["cargo", "build", "--quiet", "--bin", "zigbee2mqtt-rs", "--message-format=json"], cwd=ROOT)
    for line in out.splitlines():
        message = json.loads(line)
        if message.get("executable"):
            return str(message["executable"])
    raise SourceError("cargo build gave no zigbee2mqtt-rs executable")


def ours(pairs: list[tuple[str | None, str | None]]) -> list[dict[str, Any] | None]:
    """The Rhai definition zigbee2mqtt-rs picks for each (manufacturer, model) pair: its
    `bridge/devices` definition, or None when none matches (it would generate one)."""
    if not pairs:
        return []
    requests = []
    for manufacturer, model in pairs:
        request = [model or ""]
        if manufacturer:
            request += ["--manufacturer", manufacturer]
        requests.append(json.dumps(request))
    out = run([_zigbee2mqtt_rs(), "print-definition", "--batch"], stdin="\n".join(requests) + "\n", cwd=ROOT)
    answers: list[dict[str, Any] | None] = []
    for line in out.splitlines():
        answer = json.loads(line)
        definition = answer.get("definition")
        answers.append(definition if definition and definition.get("source") == "native" else None)
    return answers


@cache
def _scripts_by_model() -> dict[str, Path]:
    """Each `model: "<model>"` of the Rhai scripts (as written) -> the first script, in path order,
    that names it. Read once: a lookup of a whole vendor asks for hundreds of models."""
    index: dict[str, Path] = {}
    model = re.compile(r'\bmodel:\s*"((?:[^"\\]|\\.)*)"')
    for path in sorted(DEFINITIONS.rglob("*.rhai")):
        for m in model.finditer(path.read_text(errors="replace")):
            index.setdefault(m.group(1), path)
    return index


def script_of(model: str) -> Path | None:
    """The Rhai script that defines `model` (as `model: "<model>"`)."""
    return _scripts_by_model().get(model)


@cache
def _verified() -> str:
    return (ROOT / "docs/verified.yaml").read_text()


def origin_of(model: str) -> list[str]:
    """The `origin` of a model in docs/verified.yaml, as a list: `zigbee2mqtt`, `zha` or a text."""
    entry = re.compile(r'^"' + re.escape(model) + r'":\s*\{(.*)\}', re.M).search(_verified())
    if not entry:
        return []
    tokens = [t.strip() for t in re.findall(r'\s*("(?:[^"\\]|\\.)*"|[:,[\]]|[^:,[\]"]+)', entry.group(1))]
    value = lambda t: json.loads(t) if t.startswith('"') else t  # noqa: E731
    for i in range(len(tokens) - 2):
        if tokens[i] != "origin" or tokens[i + 1] != ":" or (i and tokens[i - 1] != ","):
            continue
        if tokens[i + 2] != "[":
            return [value(tokens[i + 2])]
        rest = tokens[i + 3 :]
        return [value(t) for t in rest[: rest.index("]") if "]" in rest else None] if t != ","]
    return []
