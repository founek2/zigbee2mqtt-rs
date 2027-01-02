"""zigbee2mqtt's side of a comparison: the features of a herdsman-converters definition, from
what dump.js recorded (extend calls with their arguments, Tuya datapoints)."""

from __future__ import annotations

import re
from typing import Any

from .zha import Feature

# modern extends that read fixed attributes: (cluster, attribute, expose name, kind, unit)
FIXED: dict[str, list[tuple[str, str, str, str, str | None]]] = {
    "m.onOff": [("genOnOff", "onOff", "state", "binary", None)],
    "m.battery": [("genPowerCfg", "batteryPercentageRemaining", "battery", "numeric", "%")],
    "m.temperature": [("msTemperatureMeasurement", "measuredValue", "temperature", "numeric", "°C")],
    "m.humidity": [("msRelativeHumidity", "measuredValue", "humidity", "numeric", "%")],
    "m.illuminance": [("msIlluminanceMeasurement", "measuredValue", "illuminance", "numeric", "lx")],
    "m.pressure": [("msPressureMeasurement", "measuredValue", "pressure", "numeric", "hPa")],
    "m.co2": [("msCO2", "measuredValue", "co2", "numeric", "ppm")],
    "m.soilMoisture": [("msSoilMoisture", "measuredValue", "soil_moisture", "numeric", "%")],
    "m.occupancy": [("msOccupancySensing", "occupancy", "occupancy", "binary", None)],
    "m.deviceTemperature": [("genDeviceTempCfg", "currentTemperature", "device_temperature", "numeric", "°C")],
    "m.iasZoneAlarm": [("ssIasZone", "zoneStatus", "(zone status)", "binary", None)],
    "m.windowCovering": [("closuresWindowCovering", "currentPositionLiftPercentage", "position", "numeric", "%")],
    "m.electricityMeter": [
        ("haElectricalMeasurement", "activePower", "power", "numeric", "W"),
        ("haElectricalMeasurement", "rmsVoltage", "voltage", "numeric", "V"),
        ("haElectricalMeasurement", "rmsCurrent", "current", "numeric", "A"),
        ("seMetering", "currentSummDelivered", "energy", "numeric", "kWh"),
    ],
    "m.light": [
        ("genOnOff", "onOff", "state", "binary", None),
        ("genLevelCtrl", "currentLevel", "brightness", "numeric", None),
    ],
}

ATTRIBUTE_EXTENDS = {"m.numeric": "numeric", "m.binary": "binary", "m.enumLookup": "enum", "m.text": "text"}
ACCESS = {"ALL": "rw", "STATE": "r", "STATE_GET": "r", "STATE_SET": "rw", "SET": "w"}
TUYA_KINDS = {
    "tuya.dpNumeric": "numeric",
    "tuya.dpBinary": "binary",
    "tuya.dpEnumLookup": "enum",
    "tuya.dpOnOff": "binary",
    "tuya.dpBattery": "numeric",
    "tuya.dpTemperature": "numeric",
    "tuya.dpHumidity": "numeric",
}


def definition(model: str) -> dict[str, Any] | None:
    from .sources import herdsman_dump

    return next((d for d in herdsman_dump() if d["model"] == model), None)


def features(d: dict[str, Any], zcl: dict[str, Any]) -> tuple[list[Feature], list[str]]:
    """The features of a dumped definition, and what couldn't be mapped to attributes or
    datapoints (legacy converters, vendor extends): check those by hand."""
    custom = custom_clusters(d)
    exposes = {x.get("property") or x.get("name"): x for x in (d.get("exposes") or []) if isinstance(x, dict)}
    out: list[Feature] = []
    unmapped: list[str] = []
    for ext in d.get("extend") or []:
        name = ext["name"].removeprefix("MUTATED ")
        args = ext["args"][0] if ext.get("args") and isinstance(ext["args"][0], dict) else {}
        if name in ATTRIBUTE_EXTENDS:
            out.append(attribute_feature(name, args, zcl, custom))
        elif name in TUYA_KINDS:
            out.append(tuya_extend_feature(name, args))
        elif name in FIXED:
            for cluster, attribute, expose, kind, unit in FIXED[name]:
                out.append(
                    Feature(
                        key=zcl_key(cluster, attribute, zcl, custom), name=expose, kind=kind, unit=unit, detail=name
                    )
                )
        elif name not in ("m.deviceAddCustomCluster", "m.identify", "tuya.tuyaBase", "m.deviceEndpoints"):
            unmapped.append(name)
    for dp, key, conv, *_ in (d.get("meta") or {}).get("tuyaDatapoints") or []:  # [dp, key, converter, options]
        x = exposes.get(key, {})
        out.append(
            Feature(
                key=("dp", dp),
                name=key,
                kind=x.get("type", "?"),
                access=expose_access(x),
                unit=x.get("unit"),
                range=expose_range(x),
                values=expose_values(x),
                factor=converter_factor(conv),
                detail=converter_name(conv),
            )
        )
    unmapped += [f"fz {n}" for n in d.get("from_zigbee") or [] if n != "tuya.fz.datapoints"]
    return out, unmapped


def custom_clusters(d: dict[str, Any]) -> dict[str, dict[str, Any]]:
    """The custom clusters a definition adds (m.deviceAddCustomCluster): name -> {id, attributes}."""
    out = {}
    for ext in d.get("extend") or []:
        if ext["name"] == "m.deviceAddCustomCluster" and len(ext.get("args") or []) >= 2:
            name, cluster = ext["args"][0], ext["args"][1]
            attributes = {a: v.get("ID") for a, v in (cluster.get("attributes") or {}).items()}
            out[name] = {"id": cluster.get("ID"), "attributes": attributes}
    return out


def zcl_key(cluster: str, attribute: Any, zcl: dict[str, Any], custom: dict[str, Any]) -> tuple[Any, ...]:
    """("zcl", cluster ID, attribute ID) of herdsman's names (or an `{ID, type}` attribute)."""
    c = custom.get(cluster) or zcl.get(cluster) or {}
    cid = c.get("id", cluster)
    if isinstance(attribute, dict):
        return ("zcl", cid, attribute.get("ID"))
    aid = (c.get("attributes") or {}).get(attribute)
    if aid is None and cluster in custom:  # a custom cluster that extends a standard one
        aid = (zcl.get(cluster) or {}).get("attributes", {}).get(attribute)
    return ("zcl", cid, aid if aid is not None else attribute)


def attribute_feature(name: str, args: dict[str, Any], zcl: dict[str, Any], custom: dict[str, Any]) -> Feature:
    kind = ATTRIBUTE_EXTENDS[name]
    scale = args.get("scale")
    values = None
    if kind == "enum":
        values = args.get("lookup")
    elif kind == "binary" and args.get("valueOn") is not None:
        on, off = args.get("valueOn"), args.get("valueOff")
        values = {str(on[0]): on[1], str(off[0]): off[1]} if isinstance(on, list) and isinstance(off, list) else None
    rng = None
    if any(k in args for k in ("valueMin", "valueMax", "valueStep")):
        rng = (args.get("valueMin"), args.get("valueMax"), args.get("valueStep"))
    return Feature(
        key=zcl_key(args.get("cluster", "?"), args.get("attribute", "?"), zcl, custom),
        name=args.get("name", "?"),
        kind=kind,
        access=ACCESS.get(args.get("access", "ALL"), args.get("access", "")),
        unit=args.get("unit"),
        factor=(1 / scale if isinstance(scale, int | float) and scale else None) if scale is not None else 1.0,
        range=rng,
        values=values,
        endpoint=args.get("endpointName") or args.get("endpointNames"),
        detail=name,
        extra={"category": args.get("entityCategory")},
    )


def tuya_extend_feature(name: str, args: dict[str, Any]) -> Feature:
    x = (args.get("expose") or {}).get("expose") or {}
    values = args.get("lookup")
    if values is None and args.get("valueOn") is not None:
        on, off = args["valueOn"], args["valueOff"]
        values = {str(on[0]): on[1], str(off[0]): off[1]}
    return Feature(
        key=("dp", args.get("dp")),
        name=args.get("name") or x.get("name") or name,
        kind=TUYA_KINDS[name],
        access=expose_access(x) if x else "",
        unit=x.get("unit"),
        range=expose_range(x),
        values=values,
        endpoint=args.get("endpoint"),
        detail=name,
    )


def expose_access(x: dict[str, Any]) -> str:
    access = x.get("access")
    if not isinstance(access, int):
        return ""
    return ("r" if access & 1 else "") + ("w" if access & 2 else "")


def expose_range(x: dict[str, Any]) -> tuple[Any, Any, Any] | None:
    if not any(k in x for k in ("value_min", "value_max", "value_step")):
        return None
    return (x.get("value_min"), x.get("value_max"), x.get("value_step"))


def expose_values(x: dict[str, Any]) -> dict[str, Any] | None:
    if x.get("type") == "enum" and x.get("values"):
        return {str(v): None for v in x["values"]}
    return None  # a binary expose names state values (ON / true), not the datapoint's raw ones


def converter_name(conv: Any) -> str:
    if isinstance(conv, dict):
        if "vc" in conv:
            return str(conv["vc"])
        if "fn" in conv:
            text = " ".join(str(conv["fn"]).split())
            return text if len(text) <= 80 else text[:77] + "..."
    return str(conv)


DIVIDE_BY = re.compile(r"^divideBy(\d+)")


def converter_factor(conv: Any) -> float | None:
    """shown = raw * factor of a Tuya value converter (`divideBy10` 0.1, `raw` 1); None when
    the converter does something else."""
    name = conv.get("vc") if isinstance(conv, dict) else None
    if name == "raw":
        return 1.0
    m = DIVIDE_BY.match(name or "")
    return 1 / int(m.group(1)) if m else None
