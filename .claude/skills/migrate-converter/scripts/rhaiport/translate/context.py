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

    def cluster_named(self, cluster_id: int) -> str | None:
        """The name of a cluster ID (`endpoint.read(0xe001, ..)`): the definition's custom
        clusters first, as herdsman's `Zcl.Utils.getCluster`."""
        for name, c in [*self.custom_clusters.items(), *sources.clusters().items()]:
            if c.get("ID") == cluster_id:
                return name
        return None

    def cluster(self, name: str) -> dict[str, Any] | None:
        """herdsman's cluster table entry, with the definition's custom attributes."""
        return self.custom_clusters.get(name) or sources.clusters().get(name)


def _cluster(cluster_id: int, *attrs: tuple[str, int, int]) -> dict[str, Any]:
    return {"ID": cluster_id, "attributes": {n: {"name": n, "ID": i, "type": t, "write": True} for n, i, t in attrs}}


ENUM8, INT16, UINT8 = 0x30, 0x29, 0x20
# the attributes of the clusters tuya.tuyaBase adds (tuyaClusters.addTuyaGenOnOffCluster,
# addManuSpecificTuya2Cluster, addManuSpecificTuya3Cluster in lib/tuya.ts; the others add commands)
TUYA_BASE_CLUSTERS = {
    "genOnOff": _cluster(
        0x0006,
        ("tuyaBacklightSwitch", 0x5000, ENUM8),
        ("tuyaBacklightMode", 0x8001, ENUM8),
        ("moesStartUpOnOff", 0x8002, ENUM8),
        ("tuyaOperationMode", 0x8004, ENUM8),
    ),
    "manuSpecificTuya2": _cluster(
        0xE002,
        ("alarmTemperatureMax", 0xD00A, INT16),
        ("alarmTemperatureMin", 0xD00B, INT16),
        ("alarmHumidityMax", 0xD00D, INT16),
        ("alarmHumidityMin", 0xD00E, INT16),
        ("alarmHumidity", 0xD00F, ENUM8),
        ("alarmTemperature", 0xD006, ENUM8),
        ("unknown", 0xD010, UINT8),
    ),
    "manuSpecificTuya3": _cluster(
        0xE001,
        ("powerOnBehavior", 0xD010, ENUM8),
        ("switchMode", 0xD020, ENUM8),
        ("switchType", 0xD030, ENUM8),
    ),
}


def custom_clusters(defn: Definition) -> dict[str, dict[str, Any]]:
    calls: list[Any] = []
    if any(e["name"] == "tuya.tuyaBase" for e in defn["extend"]):
        calls += [{"name": "m.deviceAddCustomCluster", "args": [n, c]} for n, c in TUYA_BASE_CLUSTERS.items()]
    for e in defn["extend"]:
        calls.append(e if e["name"] == "m.deviceAddCustomCluster" else e.get("inner") or {})
    out = {}
    for call in calls:
        if call.get("name") != "m.deviceAddCustomCluster":
            continue
        name, c = call["args"][0], call["args"][1]
        base = sources.clusters().get(name, {})
        out[name] = {
            **base,
            "attributes": {**base.get("attributes", {}), **c.get("attributes", {})},
            "custom": set(c.get("attributes", {})),
            "manufacturerCode": c.get("manufacturerCode"),
            "ID": c.get("ID", base.get("ID")),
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
