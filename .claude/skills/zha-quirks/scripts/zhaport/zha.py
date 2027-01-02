"""ZHA's registry entries (dump_registry.py's JSON): finding them, and their features."""

from __future__ import annotations

import re
from dataclasses import dataclass, field
from typing import Any

TUYA_CLUSTER = 0xEF00

Pair = tuple[str | None, str | None]  # (manufacturer, model), as ZHA's ModelInfo


@dataclass
class Feature:
    """One thing a device offers, comparable between ZHA and zigbee2mqtt.

    `key` says what it reads or writes: `("dp", 105)` a Tuya datapoint, `("zcl", cluster, attribute)`
    a ZCL attribute (the attribute's ID, or its name when it couldn't be resolved),
    `("cmd", cluster, command)` a command, `("event", cluster)` the commands a remote sends.
    """

    key: tuple[Any, ...]
    name: str
    kind: str  # numeric, binary, enum, text, button, event, mapped (ZHA: a standard entity)
    access: str = ""  # r, rw, w
    unit: str | None = None
    factor: float | None = None  # shown = raw * factor
    range: tuple[Any, Any, Any] | None = None  # min, max, step (shown units)
    values: dict[str, Any] | None = None  # name -> raw value
    endpoint: Any = None
    detail: str = ""  # where: the quirk's converter, the herdsman extend
    extra: dict[str, Any] = field(default_factory=dict)


def entries() -> list[dict[str, Any]]:
    from .sources import registry

    return registry()["entries"]


def pairs_of(entry: dict[str, Any]) -> list[Pair]:
    return [(a["manufacturer"], a["model"]) for a in entry["applies_to"]]


def find(query: str) -> list[dict[str, Any]]:
    """The entries for a model or manufacturer (exactly), else those whose model, manufacturer,
    label or file contains `query` (any case)."""
    all_entries = entries()
    exact = [e for e in all_entries if any(query in (mf, m) for mf, m in pairs_of(e))]
    if exact:
        return exact
    q = query.lower()

    def hay(e: dict[str, Any]) -> str:
        parts = [e.get("label") or "", e.get("at") or ""]
        parts += [f"{mf} {m}" for mf, m in pairs_of(e)]
        return " ".join(parts).lower()

    return [e for e in all_entries if q in hay(e)]


def kind_of(entry: dict[str, Any]) -> str:
    """`v1 quirk` (a replacement signature; ZHA turns its triggers into entities), `v2 quirk`
    (QuirkBuilder) or `cluster changes`."""
    replace = next((t for t in entry["transforms"] if t["op"] == "ReplaceZigpyDevice"), None)
    if replace and "replacement" in replace:
        return "v1 quirk"
    if entry.get("quirk"):
        return "v2 quirk"
    return "cluster changes"


def clusters_of(entry: dict[str, Any]) -> set[int]:
    """The cluster IDs an entry is known to put on the device: its v1 replacement's clusters
    and the clusters its transforms add or replace (a v2 quirk keeps the device's others)."""
    out = set()
    for t in entry["transforms"]:
        c = t.get("cluster")
        if isinstance(c, dict):
            out.add(c["id"])
        for ep in (t.get("replacement") or {}).get("endpoints", {}).values():
            for key in ("input_clusters", "output_clusters"):
                out.update(c["id"] for c in ep.get(key, []))
    return out


def custom_clusters(entry: dict[str, Any]) -> list[dict[str, Any]]:
    """The custom cluster classes an entry puts on the device (each once)."""
    seen: dict[str, dict[str, Any]] = {}
    for t in entry["transforms"]:
        c = t.get("cluster")
        if isinstance(c, dict) and c.get("custom"):
            seen.setdefault(c["class"], c)
        for part in ("replacement",):
            for ep in (t.get(part) or {}).get("endpoints", {}).values():
                for key in ("input_clusters", "output_clusters"):
                    for c in ep.get(key, []):
                        if c.get("custom"):
                            seen.setdefault(c["class"], c)
    return list(seen.values())


def datapoints(entry: dict[str, Any]) -> dict[int, list[dict[str, Any]]]:
    """The Tuya datapoints of an entry: dp -> its attribute mappings."""
    out: dict[int, list[dict[str, Any]]] = {}
    for c in custom_clusters(entry):
        for dp, mappings in (c.get("datapoints") or {}).items():
            out.setdefault(int(dp), []).extend(mappings)
    return out


ACCESS = {
    "sensor": "r",
    "binary_sensor": "r",
    "event": "r",
    "number": "rw",
    "select": "rw",
    "switch": "rw",
    "button": "w",
}
KIND = {
    "ZCLSensorMetadata": "numeric",
    "NumberMetadata": "numeric",
    "ZCLEnumMetadata": "enum",
    "SwitchMetadata": "binary",
    "BinarySensorMetadata": "binary",
    "WriteAttributeButtonMetadata": "button",
    "ZCLCommandButtonMetadata": "button",
    "ButtonEventMetadata": "event",
}


def features(entry: dict[str, Any]) -> list[Feature]:
    """The features of an entry: its entities, and the Tuya datapoints no entity shows (ZHA
    shows those through the standard cluster the datapoint is mapped to)."""
    dps = datapoints(entry)
    by_attribute = {}  # (ep_attribute, attribute name) -> dp
    for dp, mappings in dps.items():
        for m in mappings:
            names = m["attribute_name"] if isinstance(m["attribute_name"], list) else [m["attribute_name"]]
            for name in names:
                by_attribute[(m["ep_attribute"], name)] = dp
    out = []
    shown: set[int] = set()
    for e in entry.get("entities", []):
        f = entity_feature(e, by_attribute)
        if f.key[0] == "dp":
            shown.add(f.key[1])
            f.detail = converter_text(dps.get(f.key[1], []), e)
            f.factor = tuya_factor(dps.get(f.key[1], []), e, f.factor)
        out.append(f)
    for dp, mappings in sorted(dps.items()):
        if dp in shown:
            continue
        for m in mappings:
            names = m["attribute_name"] if isinstance(m["attribute_name"], list) else [m["attribute_name"]]
            out.append(
                Feature(
                    key=("dp", dp),
                    name=f"{m['ep_attribute']}.{'/'.join(names)}",
                    kind="mapped",
                    detail=converter_text([m], None),
                    endpoint=m.get("endpoint_id"),
                )
            )
    return out


def rule_features(entry: dict[str, Any], rules: list[dict[str, Any]]) -> list[Feature]:
    """ZHA's entities that match the device by model or manufacturer (platform rules), their
    attribute resolved through the entry's custom clusters."""
    attributes = {(c["id"], a["name"]): a["id"] for c in custom_clusters(entry) for a in c.get("attributes") or []}
    out = []
    for r in rules:
        name = r.get("attribute_name")
        aid = attributes.get((r["cluster_id"], name))
        platform = r.get("platform") or {}
        platform = platform.get("value") if isinstance(platform, dict) else platform
        if platform == "virtual":  # ZHA's own helpers (initialization, syncing), no entity
            continue
        out.append(
            Feature(
                key=("zcl", r["cluster_id"], aid if aid is not None else name),
                name=r.get("unique_id_suffix") or name or r["class"].rsplit(".", 1)[-1],
                kind={
                    "switch": "binary",
                    "select": "enum",
                    "number": "numeric",
                    "sensor": "numeric",
                    "binary_sensor": "binary",
                    "button": "button",
                }.get(str(platform), str(platform)),
                access=ACCESS.get(str(platform), ""),
                detail=f"ZHA {r['class'].rsplit('.', 1)[-1]} ({r['at']})",
            )
        )
    return out


def entity_feature(e: dict[str, Any], by_attribute: dict[tuple[str, str], int]) -> Feature:
    attribute = e.get("attribute") or {}
    kind = KIND.get(e["kind"], e["kind"])
    access = ACCESS.get(e["platform"], "")
    if e.get("command_name"):
        key: tuple[Any, ...] = ("cmd", e["cluster_id"], e["command_name"])
    elif kind == "event":
        key = ("event", e["cluster_id"])
    elif attribute and e["cluster_id"] == TUYA_CLUSTER and (e.get("cluster"), attribute["name"]) in by_attribute:
        key = ("dp", by_attribute[(e["cluster"], attribute["name"])])
    else:
        key = (
            "zcl",
            e["cluster_id"],
            attribute.get("id") if attribute.get("id") is not None else attribute.get("name"),
        )
    factor = None  # a standard sensor's scale is ZHA's own (battery halved): unknown here
    if e.get("multiplier") or e.get("divisor"):
        factor = (e.get("multiplier") or 1) / (e.get("divisor") or 1)
    elif e["kind"] == "NumberMetadata" or (e["kind"] == "ZCLSensorMetadata" and cluster_is_custom(e)):
        factor = 1.0
    rng = None
    if any(k in e for k in ("min", "max", "step")):
        rng = (e.get("min"), e.get("max"), e.get("step"))
    values = None
    if e.get("enum"):
        values = dict(e["enum"]["members"])
    elif kind == "binary" and e["kind"] == "SwitchMetadata":
        values = {"on": e.get("on_value", 1), "off": e.get("off_value", 0)}
        if e.get("force_inverted"):
            values = {"on": values["off"], "off": values["on"]}
    elif e["kind"] == "WriteAttributeButtonMetadata":
        values = {"press": e.get("attribute_value")}
    return Feature(
        key=key,
        name=e.get("name") or "",
        kind=kind,
        access=access,
        unit=e.get("unit"),
        factor=factor,
        range=rng,
        values=values,
        endpoint=e.get("endpoint"),
        detail=e.get("label") or "",
        extra={
            "category": e.get("category"),
            "device_class": e.get("device_class"),
            "attribute": attribute.get("name"),
            "events": e.get("events"),
        },
    )


LAMBDA = re.compile(r"^(?:converter=)?lambda (\w+): \1 ([*/]) ([0-9.]+),?$")


def tuya_factor(mappings: list[dict[str, Any]], entity: dict[str, Any], own: float | None) -> float | None:
    """shown = raw * factor of a Tuya entity: its datapoint's converter (none, `x / n`, `x * n`)
    times the entity's multiplier / divisor; None when the converter is other code."""
    mine = [
        m
        for m in mappings
        if (entity.get("attribute") or {}).get("name")
        in ([m["attribute_name"]] if isinstance(m["attribute_name"], str) else m["attribute_name"])
    ] or mappings
    conv = mine[0].get("converter") if mine else None
    factor = 1.0
    if isinstance(conv, dict):
        text = " ".join((conv.get("source") or "").split())
        m = LAMBDA.match(text)
        if not m:
            return None
        n = float(m.group(3))
        factor = n if m.group(2) == "*" else 1 / n
    return factor * (own if own is not None else 1.0)


def cluster_is_custom(e: dict[str, Any]) -> bool:
    return e["cluster_id"] >= 0xFC00


def converter_text(mappings: list[dict[str, Any]], entity: dict[str, Any] | None) -> str:
    """The converters of a datapoint, shortened (their source, or `raw`)."""
    parts = []
    for m in mappings:
        conv = m.get("converter")
        text = conv.get("source") if isinstance(conv, dict) else None
        parts.append(_short(text) if text else "raw")
    label = entity.get("label") if entity else None
    return "; ".join(parts) + (f" ({label})" if label else "")


def _short(text: str) -> str:
    text = " ".join(text.split())
    for prefix in ("converter=", "dp_converter="):
        if text.startswith(prefix):
            text = text[len(prefix) :]
    text = text.rstrip(",")
    return text if len(text) <= 80 else text[:77] + "..."
