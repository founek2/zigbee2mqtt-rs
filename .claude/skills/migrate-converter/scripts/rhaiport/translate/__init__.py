"""One dumped definition -> its Rhai script (`translate`), or Unsupported with the reason.

Pure: reads the dump, the Rust sources and herdsman's files (`sources`), writes nothing."""

import copy
import json
import re

from ..dump import Definition
from ..errors import Unsupported
from ..js import collapse
from ..rhai import indent, q
from ..translations.on_events import ON_EVENTS
from . import converters, exposes_fn
from .configure import configure
from .context import translating
from .definition import endpoints, fingerprint, white_label
from .exposes import expose
from .extends import extend
from .meta import DefinitionMeta, _bool
from .script import DeviceType, Fragment, Poll, Script

__all__ = ["Script", "Unsupported", "translate"]


def translate(defn: Definition) -> Script:
    d = copy.deepcopy(defn)  # the light meta becomes the light extend's arguments
    with translating(d) as ctx:
        on_event = []
        if d["on_event"]:
            src = collapse(d["on_event"])
            if src not in ON_EVENTS:
                raise Unsupported("onEvent")
            on_event = [ON_EVENTS[src]]
        options = _exposes(d["options"] or [], "option")
        meta = DefinitionMeta.parse(d)
        exts: list[Fragment] = list(on_event)
        for e in d["extend"]:
            exts += extend(e)
            if (
                meta.datapoints
                and meta.dp_base
                and "tuya.fz.datapoints" not in d["from_zigbee"]
                and e["name"] == "tuya.tuyaBase"
            ):
                exts.append(meta.datapoints)
        # tuya.fz.datapoints / tz.datapoints: the datapoints extend (an extend, so in `extend`;
        # without its toZigbee when the definition only lists tuya.fz.datapoints)
        if meta.datapoints and "tuya.fz.datapoints" in d["from_zigbee"]:
            exts.append(
                meta.datapoints if "tuya.tz.datapoints" in d["to_zigbee"] else f"without_to_zigbee({meta.datapoints})"
            )
        fz = [x for x in (converters.from_zigbee(n) for n in d["from_zigbee"] if n != "tuya.fz.datapoints") if x]
        tz = [x for x in (converters.to_zigbee(n) for n in d["to_zigbee"] if n != "tuya.tz.datapoints") if x]
        fz = [meta.fill(x) for x in fz + ctx.local_fz]
        tz = [meta.fill(x) for x in tz]
        exts = meta.apply_to_extends(exts)
        if meta.cover and not any("cover_position_tilt" in x for x in fz + tz):
            raise Unsupported(f"meta {sorted(meta.cover)} without cover converters")
        cfg = configure(d["configure"])
        exposes_closure = exposes_fn.closure(d) if isinstance(d["exposes"], dict) else None
        return Script(d["model"], d["vendor"], _render(d, meta, options, exposes_closure, fz, tz, exts, cfg))


def _exposes(items: list, what: str) -> list[str]:
    try:
        return [expose(x) for x in items]
    except (ValueError, KeyError) as err:
        raise Unsupported(f"{what} {err}") from err


def _render(d, meta, options, exposes_closure, fz, tz, exts, cfg) -> str:
    polls = [x.rhai for x in exts if isinstance(x, Poll)]
    device_types = [x.name for x in exts if isinstance(x, DeviceType)]
    exts = [x for x in exts if isinstance(x, str)]
    L = [
        f"// {d['vendor']} {d['model']} — {d['description']}",
        f"// Port of the zigbee-herdsman-converters definition (src/devices/{d.get('file', 'tuya.js')[:-3]}.ts, {q(d['model'])}).",
        "",
        "device(#{",
    ]
    if d["zigbee_model"]:
        L.append(f"    zigbee_model: [{', '.join(q(z) for z in d['zigbee_model'])}],")
    if d["fingerprint"]:
        L += ["    fingerprint: ["] + [f"        {fingerprint(f)}," for f in d["fingerprint"]] + ["    ],"]
    L += [f"    model: {q(d['model'])},", f"    vendor: {q(d['vendor'])},", f"    description: {q(d['description'])},"]
    ddr = meta.disable_default_response
    if ddr:
        L.append(f"    disable_default_response: {ddr if isinstance(ddr, str) else 'true'},")
    if meta.omit_optional:
        L.append("    omit_optional_level_and_color_params: true,")
    if meta.pin_code_count is not None:
        L.append(f"    pin_code_count: {meta.pin_code_count},")
    if meta.enhanced_hue:
        L.append(f"    supports_enhanced_hue: {meta.enhanced_hue if isinstance(meta.enhanced_hue, str) else 'true'},")
    if _bool(meta.raw, "publishDuplicateTransaction"):
        L.append("    publish_duplicate_transaction: true,")
    if _bool(meta.raw, "disableActionGroup"):
        L.append("    disable_action_group: true,")
    if d["white_label"]:
        L += ["    white_label: ["] + [f"        {white_label(w, d['vendor'])}," for w in d["white_label"]] + ["    ],"]
    if d["ota"]:
        L.append("    ota: true,")
    dt = cfg.device_type or (device_types[-1] if device_types else None)
    if dt:
        L.append(f"    device_type: {q(dt)},")
    if d["endpoint"]:
        L.append(f"    endpoints: {endpoints(d['endpoint'])},")
    if meta.raw.get("multiEndpoint"):
        L.append("    multi_endpoint: true,")
    if meta.raw.get("multiEndpointSkip"):
        L.append(f"    multi_endpoint_skip: {json.dumps(meta.raw['multiEndpointSkip'])},")
    if options:
        L += ["", "    options: ["] + [f"        {o}," for o in options] + ["    ],"]
    if exposes_closure:
        L += ["", *exposes_closure]
    elif d["exposes"]:
        L += ["", "    exposes: ["] + [f"        {x}," for x in _exposes(d["exposes"], "expose")] + ["    ],"]
    if fz:
        L += ["", f"    from_zigbee: [{', '.join(fz)}],"]
    if tz:
        L.append(f"    to_zigbee: [{', '.join(tz)}],")
    if exts:
        L += ["", "    extend: ["] + [f"        {x}," for x in exts] + ["    ],"]
    if polls:
        L.append(f"    poll: [{', '.join(polls)}],")
    if cfg.lines:
        L += ["", "    configure: ["] + [f"        {indent(x, 8)}," for x in cfg.lines] + ["    ],"]
    L.append("});")
    # base modules of the vendor (devices/<vendor>/base/<name>.rhai) the converters use
    imports = [f'import "{m}";' for m in sorted(set(re.findall(r"\b(local)::", "\n".join(L))))]
    if imports:
        at = L.index("device(#{")
        L[at:at] = [*imports, ""]
    return "\n".join(L) + "\n"
