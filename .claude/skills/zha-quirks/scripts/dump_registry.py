"""Dumps ZHA's device registry (zha-quirks) as JSON, for zhaport (`python3 -m zhaport`).

Runs inside the environment zha-setup.sh makes (zha-quirks and zha imported, so their code
runs), not with the system Python:

    "$(scripts/zha-setup.sh)" -I scripts/dump_registry.py > registry.json
    "$(scripts/zha-setup.sh)" -I scripts/dump_registry.py --snapshot > docs/devices/zha.json

Each entry of the registry becomes one JSON object: where it is defined, the devices it applies
to, the zigpy transforms (clusters replaced or added, with the custom clusters' attributes,
commands and Tuya datapoints), and the entities a v2 quirk defines. ZHA's own entities that match
by model or manufacturer (`zha/application/platforms`) are listed under `platform_rules`.

With --snapshot it writes only the devices instead: the zha-quirks version and, by quirk file, the
(manufacturer, model) pairs its quirks apply to, a null manufacturer for any. That is what
`zigbee2mqtt-rs print-definition --zha-coverage` counts for the documentation site and the
README's badge (ci/docs-data.sh).
"""

from __future__ import annotations

import dataclasses
import enum
import inspect
import json
import sys
import warnings
from collections.abc import Callable, Mapping
from importlib.metadata import version
from pathlib import Path
from typing import Any

warnings.simplefilter("ignore")

import attrs  # noqa: E402
import zha  # noqa: E402
import zhaquirks  # noqa: E402
import zigpy.zcl  # noqa: E402

ROOTS = (Path(zhaquirks.__file__).parent.parent, Path(zha.__file__).parent.parent)


def where(obj: Any) -> str | None:
    """`zhaquirks/tuya/ts0207.py:42` of a class or function, None when unknown."""
    try:
        file = inspect.getsourcefile(obj)
        _, line = inspect.getsourcelines(obj)
    except (TypeError, OSError):
        return None
    if file is None:
        return None
    path = Path(file)
    for root in ROOTS:
        if path.is_relative_to(root):
            return f"{path.relative_to(root)}:{line}"
    return f"{path.name}:{line}"


def source(fn: Callable[..., Any]) -> str | None:
    """The source text of a converter (a lambda: its line, trimmed)."""
    try:
        text = inspect.getsource(fn).strip()
    except (TypeError, OSError):
        return None
    return text if len(text) <= 600 else text[:600] + " …"


def qualname(cls: type) -> str:
    return f"{cls.__module__}.{cls.__qualname__}"


def plain(x: Any, depth: int = 0) -> Any:
    """`x` as JSON data: enums by name and value, classes by name, functions with their source."""
    if depth > 12:
        return repr(x)
    if x is None or isinstance(x, bool | str):
        return x
    if type(x).__name__ == "UndefinedType":  # zigpy / zhaquirks UNDEFINED: not set
        return None
    if isinstance(x, enum.Enum):
        return {"name": x.name, "value": plain(x.value, depth + 1)}
    if isinstance(x, int):
        return int(x)
    if isinstance(x, float):
        return float(x)
    if isinstance(x, bytes):
        return x.hex()
    if isinstance(x, type):
        if issubclass(x, enum.Enum):
            return {"enum": x.__name__, "members": {m.name: plain(m.value, depth + 1) for m in x}}
        if issubclass(x, zigpy.zcl.Cluster):
            return {"cluster_class": qualname(x), "id": x.cluster_id}
        return {"class": qualname(x)}
    if callable(x) and (inspect.isfunction(x) or inspect.ismethod(x)):
        return {"callable": x.__qualname__, "at": where(x), "source": source(x)}
    if attrs.has(type(x)):
        out = {"__type": type(x).__name__}
        for f in attrs.fields(type(x)):
            out[f.name] = plain(getattr(x, f.name), depth + 1)
        return out
    if dataclasses.is_dataclass(x) and not isinstance(x, type):
        out = {"__type": type(x).__name__}
        for f in dataclasses.fields(x):
            out[f.name] = plain(getattr(x, f.name), depth + 1)
        return out
    if isinstance(x, Mapping):
        return {key_text(k): plain(v, depth + 1) for k, v in x.items()}
    if isinstance(x, list | tuple | set | frozenset):
        items = [plain(v, depth + 1) for v in x]
        return sorted(items, key=str) if isinstance(x, set | frozenset) else items
    if hasattr(x, "_asdict"):
        return plain(x._asdict(), depth + 1)
    return repr(x)


def key_text(k: Any) -> str:
    if isinstance(k, tuple):
        return "|".join(str(p) for p in k)
    if isinstance(k, enum.Enum):
        return k.name
    return str(k)


def standard_cluster(cluster_id: int) -> type[zigpy.zcl.Cluster] | None:
    return zigpy.zcl.Cluster._registry.get(cluster_id)


def attribute_def(cls: type[zigpy.zcl.Cluster], name: str) -> Any:
    for a in cls.attributes.values():
        if a.name == name:
            return a
    return None


def describe_attribute(a: Any) -> dict[str, Any]:
    return {
        "id": int(a.id),
        "name": a.name,
        "type": getattr(a.type, "__name__", repr(a.type)),
        "access": str(a.access) if a.access is not None else None,
        "manufacturer_specific": bool(a.is_manufacturer_specific),
        "manufacturer_code": plain(a.manufacturer_code),
    }


def text_attr(cls: type, name: str) -> str | None:
    """A class attribute that is text (some clusters make `name` a property)."""
    value = getattr(cls, name, None)
    return value if isinstance(value, str) else None


def describe_cluster(cls: type[zigpy.zcl.Cluster]) -> dict[str, Any]:
    """A cluster class; for a custom one, the attributes and commands it adds to the standard
    cluster of its ID."""
    base = standard_cluster(cls.cluster_id)
    custom = cls.__module__.startswith("zhaquirks")
    out: dict[str, Any] = {
        "id": cls.cluster_id,
        "name": text_attr(cls, "name"),
        "ep_attribute": text_attr(cls, "ep_attribute"),
        "class": qualname(cls),
        "custom": custom,
        "standard": qualname(base) if base else None,
    }
    if not custom:
        return out
    out["at"] = where(cls)
    override = getattr(cls, "manufacturer_id_override", None)
    if isinstance(override, int):  # UNDEFINED: the device's own code
        out["manufacturer_id_override"] = int(override)
    base_attrs = set(base.attributes) if base else set()
    # only what the quirk adds to the standard cluster (all of a cluster that isn't standard)
    out["attributes"] = [describe_attribute(a) for aid, a in sorted(cls.attributes.items()) if aid not in base_attrs]
    for kind in ("server_commands", "client_commands"):
        base_cmds = set(getattr(base, kind, {})) if base else set()
        out[kind] = [
            {"id": int(cid), "name": c.name}
            for cid, c in sorted(getattr(cls, kind, {}).items())
            if cid not in base_cmds
        ]
    constants = getattr(cls, "_CONSTANT_ATTRIBUTES", None)
    if constants:
        out["constant_attributes"] = {str(k): plain(v) for k, v in constants.items()}
    dps = getattr(cls, "dp_to_attribute", None)
    if dps:
        out["datapoints"] = {str(dp): describe_dp(m) for dp, m in sorted(dps.items())}
    return out


def describe_dp(mapping: Any) -> list[dict[str, Any]]:
    """A Tuya datapoint's attribute mappings (one, or several for `tuya_dp_multi`)."""
    mappings = mapping if isinstance(mapping, list | tuple) else [mapping]
    out = []
    for m in mappings:
        names = m.attribute_name
        out.append(
            {
                "ep_attribute": m.ep_attribute,
                "attribute_name": list(names) if isinstance(names, tuple) else names,
                "endpoint_id": plain(m.endpoint_id),
                "converter": plain(m.converter) if m.converter else None,
                "dp_converter": plain(getattr(m, "dp_converter", None)) if getattr(m, "dp_converter", None) else None,
            }
        )
    return out


def transform(t: Any) -> dict[str, Any]:
    """One zigpy transform of an entry, its cluster described."""
    out: dict[str, Any] = {"op": type(t).__name__}
    if type(t).__name__ == "ReplaceZigpyDevice":
        cls = t.device_cls
        out["device_class"] = qualname(cls)
        out["at"] = where(cls)
        for part in ("signature", "replacement"):
            value = getattr(cls, part, None)
            if value:
                out[part] = endpoints_of(value)
        return out
    for f in dataclasses.fields(t) if dataclasses.is_dataclass(t) else []:
        value = getattr(t, f.name)
        if isinstance(value, type) and issubclass(value, zigpy.zcl.Cluster):
            out[f.name] = describe_cluster(value)
        else:
            out[f.name] = plain(value)
    return out


def endpoints_of(part: Mapping[str, Any]) -> dict[str, Any]:
    """A v1 quirk's `signature` or `replacement`, cluster classes described."""
    out: dict[str, Any] = {}
    for key, value in part.items():
        if key != "endpoints":
            out[key] = plain(value)
            continue
        eps = {}
        for ep_id, ep in value.items():
            e: dict[str, Any] = {}
            for k, v in ep.items():
                if k in ("input_clusters", "output_clusters"):
                    e[k] = [describe_cluster(c) if isinstance(c, type) else {"id": int(c)} for c in v]
                else:
                    e[k] = plain(v)
            eps[str(ep_id)] = e
        out["endpoints"] = eps
    return out


def entry_json(e: Any) -> dict[str, Any]:
    m = e.device_match
    src = e.source
    out: dict[str, Any] = {
        "at": where_of_source(src),
        "module": src.module if src else None,
        "label": src.label if src else None,
        "applies_to": [{"manufacturer": mi.manufacturer, "model": mi.model} for mi in m.applies_to],
        "filters": [{"name": getattr(f, "__name__", type(f).__name__), "at": where(f)} for f in m.filters],
        "firmware_version_min": plain(m.firmware_version_min),
        "firmware_version_max": plain(m.firmware_version_max),
        "transforms": [transform(t) for t in e.zigpy_transforms],
    }
    definition = getattr(e.zha_device_factory, "quirk_definition", None)
    if definition is not None:
        clusters = cluster_classes(e.zigpy_transforms)
        out["entities"] = [entity(m, clusters) for m in definition.entity_metadata]
        out["quirk"] = plain(definition)
    return out


ClusterKey = tuple[int | None, int, int]  # endpoint (None: every one), cluster ID, 0 server / 1 client


def cluster_classes(transforms: Any) -> dict[ClusterKey, type[zigpy.zcl.Cluster]]:
    """The cluster classes an entry puts on the device, by endpoint, ID and side."""
    out: dict[ClusterKey, type[zigpy.zcl.Cluster]] = {}
    for t in transforms:
        name = type(t).__name__
        cls = getattr(t, "cluster", None)
        if name in ("AddCluster", "ReplaceCluster") and isinstance(cls, type):
            side = int(getattr(t, "cluster_type", 0) or 0)
            out[(int(t.endpoint_id), cls.cluster_id, side)] = cls
        elif name == "ReplaceClusterOccurrences" and isinstance(cls, type):
            for side in t.cluster_types:
                out[(None, cls.cluster_id, int(side))] = cls
        elif name == "ReplaceZigpyDevice":
            replacement = getattr(t.device_cls, "replacement", None) or {}
            for ep_id, ep in replacement.get("endpoints", {}).items():
                for side, key in ((0, "input_clusters"), (1, "output_clusters")):
                    for c in ep.get(key, []):
                        if isinstance(c, type):
                            out[(int(ep_id), c.cluster_id, side)] = c
    return out


def entity(m: Any, clusters: dict[ClusterKey, type[zigpy.zcl.Cluster]]) -> dict[str, Any]:
    """An entity of a v2 quirk, its attribute resolved to the cluster class on the device."""
    side = int(getattr(m.cluster_type, "value", 0))
    cluster_id = int(m.cluster_id)
    cls = (
        clusters.get((int(m.endpoint_id), cluster_id, side))
        or clusters.get((None, cluster_id, side))
        or standard_cluster(cluster_id)
    )
    out: dict[str, Any] = {
        "kind": type(m).__name__,
        "platform": plain(m.entity_platform),
        "category": plain(m.entity_type),
        "endpoint": int(m.endpoint_id),
        "cluster_id": cluster_id,
        "cluster": text_attr(cls, "ep_attribute") if cls else None,
        "client": side == 1,
        "name": m.translation_key or m.unique_id_suffix or getattr(m, "attribute_name", None),
        "label": m.fallback_name,
    }
    attribute_name = getattr(m, "attribute_name", None)
    if attribute_name:
        a = attribute_def(cls, attribute_name) if cls else None
        out["attribute"] = describe_attribute(a) if a else {"name": attribute_name, "id": None}
    for key in (
        "command_name",
        "args",
        "kwargs",
        "attribute_value",
        "unit",
        "device_class",
        "state_class",
        "multiplier",
        "divisor",
        "min",
        "max",
        "step",
        "mode",
        "on_value",
        "off_value",
        "force_inverted",
        "invert_attribute_name",
        "attribute_converter",
        "reporting_config",
        "events",
    ):
        value = getattr(m, key, None)
        if value not in (None, (), {}, False):
            out[key] = plain(value)
    enum_cls = getattr(m, "enum", None)
    if enum_cls is not None:
        out["enum"] = plain(enum_cls)
    return out


def where_of_source(src: Any) -> str | None:
    if src is None or src.file is None:
        return None
    path = Path(src.file)
    for root in ROOTS:
        if path.is_relative_to(root):
            return f"{path.relative_to(root)}:{src.line}"
    return f"{path.name}:{src.line}"


def platform_rules() -> list[dict[str, Any]]:
    """ZHA's entities (not quirks) that match by model or manufacturer."""
    from zha.application.platforms import ENTITY_REGISTRY

    out = []
    for cluster_id, classes in sorted(ENTITY_REGISTRY.items(), key=lambda kv: int(kv[0])):
        for cls in classes:
            match = getattr(cls, "_cluster_match", None)
            models = getattr(match, "models", None)
            manufacturers = getattr(match, "manufacturers", None)
            if not models and not manufacturers:
                continue
            out.append(
                {
                    "cluster_id": int(cluster_id),
                    "class": qualname(cls),
                    "at": where(cls),
                    "platform": plain(getattr(cls, "PLATFORM", None)),
                    "attribute_name": text_attr(cls, "_attribute_name"),
                    "unique_id_suffix": text_attr(cls, "_unique_id_suffix"),
                    "models": sorted(models) if models else [],
                    "manufacturers": sorted(manufacturers) if manufacturers else [],
                }
            )
    return out


def snapshot(registry: Any) -> dict[str, Any]:
    files: dict[str, set[tuple[str | None, str]]] = {}
    for e in registry:
        if type(e).__name__ != "QuirkRegistryEntry":
            continue
        at = where_of_source(e.source) or "?"
        pairs = files.setdefault(at.rsplit(":", 1)[0], set())
        pairs.update((mi.manufacturer, mi.model) for mi in e.device_match.applies_to if mi.model)
    return {
        "version": version("zha-quirks"),
        "files": {
            f: [{"manufacturer": mf, "model": m} for mf, m in sorted(pairs, key=lambda p: (p[1], p[0] or ""))]
            for f, pairs in sorted(files.items())
            if pairs
        },
    }


def main() -> None:
    zhaquirks.setup()
    from zha.quirks import DEVICE_REGISTRY

    if sys.argv[1:] == ["--snapshot"]:
        json.dump(snapshot(DEVICE_REGISTRY), sys.stdout, indent=1)
        return
    if sys.argv[1:]:
        sys.exit(f"usage: {sys.argv[0]} [--snapshot]")
    entries = []
    for e in DEVICE_REGISTRY:
        if type(e).__name__ != "QuirkRegistryEntry":
            continue  # Green Power devices: zigbee2mqtt-rs defines those natively
        try:
            entries.append(entry_json(e))
        except Exception as err:
            entries.append({"at": where_of_source(e.source), "error": f"{type(err).__name__}: {err}"})
    json.dump(
        {
            "versions": {"zha-quirks": version("zha-quirks"), "zha": version("zha"), "zigpy": version("zigpy")},
            "entries": entries,
            "platform_rules": platform_rules(),
        },
        sys.stdout,
    )


if __name__ == "__main__":
    main()
