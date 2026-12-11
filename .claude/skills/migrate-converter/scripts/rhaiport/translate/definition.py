"""The parts of a definition that say which devices it matches: fingerprints, white labels and
endpoint names."""

import json
import re

from ..errors import Unsupported
from ..js import js_obj
from ..rhai import q
from ..translations.endpoints import ENDPOINTS

FINGERPRINT_KEYS = {
    "modelID": "model_id",
    "manufacturerName": "manufacturer_name",
    "applicationVersion": "app_version",
    "priority": "priority",
    "softwareBuildID": "sw_build_id",
    "type": "type",
    "manufacturerID": "manufacturer_id",
    "dateCode": "date_code",
    "hardwareVersion": "hardware_version",
    "stackVersion": "stack_version",
    "zclVersion": "zcl_version",
    "powerSource": "power_source",
    "endpoints": "endpoints",
}
ENDPOINT_KEYS = {
    "ID": "id",
    "profileID": "profile_id",
    "deviceID": "device_id",
    "inputClusters": "input_clusters",
    "outputClusters": "output_clusters",
}


def fingerprint(f):
    if set(f) - set(FINGERPRINT_KEYS):
        raise Unsupported(f"fingerprint {sorted(set(f) - set(FINGERPRINT_KEYS))}")

    def endpoint(e):
        if set(e) - set(ENDPOINT_KEYS):
            raise Unsupported(f"fingerprint endpoint {sorted(set(e) - set(ENDPOINT_KEYS))}")
        return "#{ " + ", ".join(f"{ENDPOINT_KEYS[k]}: {json.dumps(v)}" for k, v in e.items()) + " }"

    parts = []
    for k, v in f.items():
        value = (
            "[" + ", ".join(endpoint(e) for e in v) + "]"
            if k == "endpoints"
            else q(v)
            if isinstance(v, str)
            else json.dumps(v)
        )
        parts.append(f"{FINGERPRINT_KEYS[k]}: {value}")
    return "#{ " + ", ".join(parts) + " }"


def endpoint_fn(src):
    m = re.fullmatch(r"\(?\w*\)? => \((\{[^}]*\})\)", re.sub(r"\s+", " ", src.strip()))
    if m:
        return js_obj(m.group(1))
    m = re.search(r"return (\{[^}]*\});?\s*\}?\s*$", src.strip())
    if not m or "if" in src or "?" in src:
        raise Unsupported("endpoint function")
    return js_obj(m.group(1))


def endpoints(src: str) -> str:
    """The definition's `endpoints:`: a closure (translations.endpoints) or a map of names."""
    closure = ENDPOINTS.get(src)
    if closure:
        return closure
    eps = endpoint_fn(src)
    return (
        "#{ "
        + ", ".join(f"{q(k) if not k.isidentifier() or k in ('default',) else k}: {v}" for k, v in eps.items())
        + " }"
    )


def white_label(w: dict, vendor: str) -> str:
    # findByDevice: `vendor: match.vendor ?? definition.vendor`
    parts = [f"vendor: {q(w.get('vendor', vendor))}", f"model: {q(w['model'])}"]
    if w.get("description"):
        parts.append(f"description: {q(w['description'])}")
    if w.get("fingerprint"):
        parts.append("fingerprint: [" + ", ".join(fingerprint(f) for f in w["fingerprint"]) + "]")
    return "#{ " + ", ".join(parts) + " }"
