"""The definition being translated, for the translators that depend on more than their arguments
(the device file, the definition's custom clusters, local converters an extend adds)."""

from collections.abc import Iterator
from contextlib import contextmanager
from contextvars import ContextVar
from dataclasses import dataclass, field
from typing import Any

from .. import sources
from ..dump import Definition


@dataclass
class Context:
    defn: Definition
    # converters an extend leaves to the script's `from_zigbee` (meter.METER_LOCAL)
    local_fz: list[str] = field(default_factory=list)
    # m.deviceAddCustomCluster (possibly through a vendor wrapper): herdsman's cluster with the
    # custom attributes added, `custom` naming them
    custom_clusters: dict[str, dict[str, Any]] = field(default_factory=dict)

    @property
    def file(self) -> str:
        """herdsman's device file of the definition (`tuya.js`)."""
        return self.defn.get("file", "tuya.js")

    def cluster(self, name: str) -> dict[str, Any] | None:
        """herdsman's cluster table entry, with the definition's custom attributes."""
        return self.custom_clusters.get(name) or sources.clusters().get(name)


def custom_clusters(defn: Definition) -> dict[str, dict[str, Any]]:
    out = {}
    for e in defn["extend"]:
        call: Any = e if e["name"] == "m.deviceAddCustomCluster" else e.get("inner") or {}
        if call.get("name") != "m.deviceAddCustomCluster":
            continue
        name, c = call["args"][0], call["args"][1]
        base = sources.clusters().get(name, {})
        out[name] = {
            **base,
            "attributes": {**base.get("attributes", {}), **c.get("attributes", {})},
            "custom": set(c.get("attributes", {})),
            "manufacturerCode": c.get("manufacturerCode"),
        }
    return out


_CURRENT: ContextVar[Context] = ContextVar("rhaiport_definition")


@contextmanager
def translating(defn: Definition) -> Iterator[Context]:
    """Makes `defn` the definition of `current()` for the block."""
    token = _CURRENT.set(Context(defn, custom_clusters=custom_clusters(defn)))
    try:
        yield _CURRENT.get()
    finally:
        _CURRENT.reset(token)


def current() -> Context:
    """The definition being translated (`translating`)."""
    return _CURRENT.get()
