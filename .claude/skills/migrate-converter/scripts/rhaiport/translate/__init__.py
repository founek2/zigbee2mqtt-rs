"""One dumped definition -> its Rhai script (`translate`), or Unsupported with the reason.

Pure: reads the dump, the Rust sources and herdsman's files (`sources`), writes nothing."""

import copy
import json
import re
from functools import partial

from ..dump import Definition, Extend
from ..errors import Unsupported
from ..js import collapse
from ..rhai import indent, q
from ..translations.on_events import ON_EVENTS
from . import converters, exposes_fn
from .configure import configure
from .context import current, translating
from .definition import endpoints, fingerprint, white_label
from .draft import MARK, attempt, dedent, drafting, gap, is_gap, js_source, unsupported
from .exposes import expose
from .extends import extend
from .meta import DefinitionMeta, _bool
from .script import DeviceType, Fragment, Poll, Script
from .tuya_exposes import expose_list

__all__ = ["Script", "Unsupported", "translate"]


def translate(defn: Definition, draft: bool = False) -> Script:
    """The script of a definition; Unsupported names the first part that doesn't translate. A
    `draft` marks such parts as gaps instead (`draft.py`), with a header counting them."""
    d = copy.deepcopy(defn)  # the light meta becomes the light extend's arguments
    with translating(d, draft) as ctx:
        on_event: list[Fragment] = []
        if d["on_event"]:
            on_event = [attempt(partial(_on_event, d["on_event"]), d["on_event"])]
        options = _exposes(d["options"] or [], "option")
        meta, meta_gap = _meta(d)
        exts: list[Fragment] = list(on_event)
        for e in d["extend"]:
            got = attempt(partial(extend, e), _extend_source(e))
            exts += got if isinstance(got, list) else [got]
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
        fz = [_converter(converters.from_zigbee, n) for n in d["from_zigbee"] if n != "tuya.fz.datapoints"]
        tz = [_converter(converters.to_zigbee, n) for n in d["to_zigbee"] if n != "tuya.tz.datapoints"]
        fz_rhai: list[str] = [meta.fill(x) for x in fz + ctx.local_fz if x]
        tz_rhai: list[str] = [meta.fill(x) for x in tz if x]
        exts = meta.apply_to_extends(exts)
        if meta.cover and not any("cover_position_tilt" in x for x in fz_rhai + tz_rhai):
            exts.append(unsupported(f"meta {sorted(meta.cover)} without cover converters"))
        cfg = configure(d["configure"])
        exposes_closure = None
        if isinstance(d["exposes"], dict):
            exposes_closure = attempt(partial(exposes_fn.closure, d), js_source(d["exposes"]))
        text = _render(d, meta, meta_gap, options, exposes_closure, fz_rhai, tz_rhai, exts, cfg)
        if draft:
            text = (
                f"// DRAFT (rhaiport draft): {ctx.gaps} {'gap' if ctx.gaps == 1 else 'gaps'} marked {MARK}. Port"
                " each by hand,\n// compare, then remove the marks and this line.\n" + text
            )
        return Script(d["model"], d["vendor"], text)


def _on_event(src: str) -> str:
    rhai = ON_EVENTS.get(collapse(src))
    if rhai is None:
        raise Unsupported("onEvent")
    return rhai


def _extend_source(e: Extend) -> str:
    """The extend as herdsman's definition writes it: its call, with a device file's own
    function's source (or what an object literal adds)."""
    if e["name"] == "UNKNOWN":
        return "\n".join([f"an extend of src/devices/{current().file[:-3]}.ts adding:", *_adds(e)])
    call = f"{e['name']}({', '.join(js_source(a) for a in e.get('args') or [])})"
    if "part" in e:
        call += f", its extend {e['part']}"
    if e.get("source"):
        return f"{call}, defined as:\n{dedent(e['source'])}"
    if "adds" in e:
        return "\n".join([f"{call}, adding:", *_adds(e)])
    return call


def _adds(e: Extend) -> list[str]:
    lines = []
    for k, v in (e.get("adds") or {}).items():
        for x in v if isinstance(v, list) else [v]:
            src = dedent(x) if isinstance(x, str) else json.dumps(x)
            if k in ("from_zigbee", "to_zigbee") and src.startswith("LOCAL:"):
                src = dedent(json.loads(src[len("LOCAL:") :]).get("src", ""))
            lines.append(f"{k}: {src}")
    return lines


def _converter(translate_one, name: str) -> str | None:
    if not name.startswith("LOCAL:"):
        return attempt(partial(translate_one, name))
    local = json.loads(name[len("LOCAL:") :])
    head = ", ".join(f"{k}: {json.dumps(local[k])}" for k in ("cluster", "type", "key") if k in local)
    return attempt(partial(translate_one, name), dedent(local.get("src", "")), f"local converter {{ {head} }}")


def _meta(d: Definition) -> tuple[DefinitionMeta, str | None]:
    """The meta; in a draft, without the first key that keeps it from translating (a gap)."""
    try:
        return DefinitionMeta.parse(d), None
    except Unsupported as e:
        if not drafting():
            raise
        reason = str(e)
    meta = dict(d["meta"] or {})
    for k in meta:
        trial: Definition = {**d, "meta": {x: v for x, v in meta.items() if x != k}}
        try:
            parsed = DefinitionMeta.parse(trial)
        except Unsupported:
            continue
        d["meta"] = trial["meta"]
        return parsed, gap(reason, f"meta.{k} = {js_source(meta[k])}")
    d["meta"] = {}
    return DefinitionMeta.parse(d), gap(reason, f"meta = {js_source(meta)}")


def _expose(x: dict, what: str) -> str:
    try:
        return expose(x)
    except (ValueError, KeyError) as err:
        raise Unsupported(f"{what} {err}") from err


def _exposes(items: list, what: str) -> list[str]:
    return expose_list(items, lambda x: attempt(partial(_expose, x, what), json.dumps(x)))


def _item(x: str, n: int = 8, reindent: bool = False) -> str:
    """An item of a list of the script, one per line (a gap without a comma); a multi-line item
    is indented for its place with `reindent`, else it already is."""
    if is_gap(x):
        return " " * n + indent(x, n)
    return " " * n + (indent(x, n) if reindent else x) + ","


def _converters(key: str, xs: list[str]) -> list[str]:
    if any(is_gap(x) for x in xs):
        return [f"    {key}: ["] + [_item(x) for x in xs] + ["    ],"]
    return [f"    {key}: [{', '.join(xs)}],"]


def _render(d, meta, meta_gap, options, exposes_closure, fz, tz, exts, cfg) -> str:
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
        fps = [attempt(partial(fingerprint, f), js_source(f)) for f in d["fingerprint"]]
        L += ["    fingerprint: ["] + [_item(f) for f in fps] + ["    ],"]
    L += [f"    model: {q(d['model'])},", f"    vendor: {q(d['vendor'])},", f"    description: {q(d['description'])},"]
    if d.get("version"):
        L.append(f"    version: {q(d['version'])},")
    if meta_gap:
        L.append(_item(meta_gap, 4))
    ddr = meta.disable_default_response
    if ddr:
        L.append(f"    disable_default_response: {ddr if isinstance(ddr, str) else 'true'},")
    if meta.omit_optional:
        L.append("    omit_optional_level_and_color_params: true,")
    if meta.pin_code_count is not None:
        L.append(f"    pin_code_count: {meta.pin_code_count},")
    if meta.timeout is not None:
        L.append(f"    timeout: {meta.timeout},")
    if meta.enhanced_hue:
        L.append(f"    supports_enhanced_hue: {meta.enhanced_hue if isinstance(meta.enhanced_hue, str) else 'true'},")
    if _bool(meta.raw, "publishDuplicateTransaction"):
        L.append("    publish_duplicate_transaction: true,")
    if _bool(meta.raw, "disableActionGroup"):
        L.append("    disable_action_group: true,")
    if _bool(meta.raw, "separateWhite"):
        L.append("    separate_white: true,")
    if _bool(meta.raw, "tuyaColorTempInMireds"):
        L.append("    tuya_color_temp_in_mireds: true,")
    if d["white_label"]:
        wls = [attempt(partial(white_label, w, d["vendor"]), js_source(w)) for w in d["white_label"]]
        L += ["    white_label: ["] + [_item(w) for w in wls] + ["    ],"]
    if d["ota"]:
        L.append("    ota: true,")
    dt = cfg.device_type or (device_types[-1] if device_types else None)
    if dt:
        L.append(f"    device_type: {q(dt)},")
    if d["endpoint"]:
        eps = attempt(partial(endpoints, d["endpoint"]), d["endpoint"])
        L.append(_item(eps, 4) if is_gap(eps) else f"    endpoints: {eps},")
    if meta.raw.get("multiEndpoint"):
        L.append("    multi_endpoint: true,")
    if meta.raw.get("multiEndpointSkip"):
        L.append(f"    multi_endpoint_skip: {json.dumps(meta.raw['multiEndpointSkip'])},")
    if options:
        L += ["", "    options: ["] + [_item(o) for o in options] + ["    ],"]
    if is_gap(exposes_closure):
        L += ["", "    exposes: [", _item(exposes_closure), "    ],"]
    elif exposes_closure:
        L += ["", *exposes_closure]
    elif d["exposes"]:
        L += ["", "    exposes: ["] + [_item(x) for x in _exposes(d["exposes"], "expose")] + ["    ],"]
    if fz:
        L += ["", *_converters("from_zigbee", fz)]
    if tz:
        L += _converters("to_zigbee", tz)
    if exts:
        L += ["", "    extend: ["] + [_item(x) for x in exts] + ["    ],"]
    if polls:
        L.append(f"    poll: [{', '.join(polls)}],")
    if cfg.lines:
        L += ["", "    configure: ["] + [_item(x, reindent=True) for x in cfg.lines] + ["    ],"]
    L.append("});")
    # base modules of the vendor (crates/devices/definitions/<vendor>/base/<name>.rhai) the converters use
    imports = [f'import "{m}";' for m in sorted(set(re.findall(r"\b(local)::", "\n".join(L))))]
    if imports:
        at = L.index("device(#{")
        L[at:at] = [*imports, ""]
    return "\n".join(L) + "\n"
