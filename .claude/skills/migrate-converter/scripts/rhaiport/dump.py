"""The definitions js/dump.js writes (`node js/dump.js > defs.json`), one JSON object each."""

import json
import os
from pathlib import Path
from typing import Any, NotRequired, TypedDict

DEFS_ENV = "RHAIPORT_DEFS"


class Extend(TypedDict):
    """A recorded extend call: `name` (`m.onOff`, `tuya.modernExtend.tuyaBase`, `MUTATED m.light`,
    a device file's own `control4.sr260`), its `args`, and for a vendor wrapper returning an m.*
    result, that `inner` call. A MUTATED extend (changed by a wrapper after the call) has the
    `diff` of the fields changed; one of several extends a call returned has its index as `part`.
    A device file's own extend has its function's `source` (when it is a function) and what it
    `adds`; so has an UNKNOWN extend (an object literal in the definition): from_zigbee, to_zigbee,
    exposes, configure, on_event, meta."""

    name: str
    args: NotRequired[list[Any]]
    inner: NotRequired["Extend | None"]
    diff: NotRequired[dict[str, Any]]
    part: NotRequired[int]
    adds: NotRequired[dict[str, Any]]
    source: NotRequired[str]


class Definition(TypedDict):
    """A herdsman definition. Functions are `{"fn": source}`; converters are names (`fz.on_off`) or
    `LOCAL:<json>` for converters local to a device file (with their `src`, `cluster`, `type`)."""

    model: str
    vendor: str
    description: str
    file: str  # the device file (`tuya.js`)
    kind: str | None  # light / switch / cover / climate / lock / fan / sensor / other (by the exposes)
    dp: bool  # built on Tuya datapoints
    zigbee_model: list[str]
    fingerprint: list[dict[str, Any]]
    white_label: list[dict[str, Any]]
    from_zigbee: list[str]
    to_zigbee: list[str]
    extend: list[Extend]
    exposes: list[dict[str, Any]] | dict[str, str]  # a list, or an exposes function
    options: list[dict[str, Any]] | None
    meta: dict[str, Any] | None
    configure: str | list[str] | None
    on_event: str | None
    endpoint: str | None
    ota: Any
    version: str | None


def defs_path(given: str | None = None) -> Path:
    """The dump: `--defs`, else $RHAIPORT_DEFS."""
    path = given or os.environ.get(DEFS_ENV)
    if not path:
        raise SystemExit(f"no definitions: pass --defs or set {DEFS_ENV} (node js/dump.js > defs.json)")
    return Path(path).resolve()


def load(path: Path) -> list[Definition]:
    with open(path) as f:
        return json.load(f)


def by_model(defs: list[Definition]) -> dict[str, Definition]:
    """The definitions by model (the last of a model wins, as with herdsman's lookup by model)."""
    return {d["model"]: d for d in defs}
