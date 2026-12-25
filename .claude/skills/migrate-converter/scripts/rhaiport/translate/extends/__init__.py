"""Extends -> fragments: Rhai for the definition's `extend:` list, or definition keys.

`extend(e)` tries, in order: the MUTATED forms (`mutated`), an `fzConvert` option, Develco's
presets of m.* extends, the option tables (`generic.EXTEND_ARGS`, `generic.NUMERIC_PRESETS`), the
vendor extends without arguments (`vendors.VENDOR_EXTENDS`), then the registered handlers
(`registry.extend`)."""

from typing import Any

from ...dump import Extend
from ...errors import Unsupported
from ...rhai import q
from ...translations.fz_converts import FZ_CONVERTS
from ..script import Fragment
from . import generic, light, thermostat, tuya, vendors  # noqa: F401 - they register their handlers
from .generic import EXTEND_ARGS, NUMERIC_PRESETS, generic_extend
from .mutated import mutated
from .registry import HANDLERS, NoMatch
from .vendors import DEVELCO_PRESETS, PART_EXTENDS, VENDOR_EXTENDS


def extend(e: Extend) -> list[Fragment]:
    """An extend's translation; a vendor wrapper this doesn't know falls back to the m.* call it
    returned unchanged (dump.js `inner`: lumi.lumiCurtainSpeed -> m.numeric({...}), tuya.dpOnOff ->
    tuya.dpBinary({...}))."""
    try:
        return known_extend(e)
    except Unsupported:
        inner = e.get("inner")
        if not inner or not inner["name"].startswith(("m.", "tuya.")):
            raise
        return known_extend(inner)


def known_extend(e: Extend) -> list[Fragment]:
    if "part" in e:
        # one of the extends a call returned (dump.js `part`), not the call's whole result
        part = PART_EXTENDS.get((e["name"], e["part"]))
        if part is None or "args" not in e:
            raise Unsupported(f"extend {e['name']}[{e['part']}]")
        return [part(e["args"])]
    if e["name"].startswith("MUTATED"):
        return mutated(e)
    if "args" not in e:
        raise Unsupported(f"extend {e['name']}")
    n, args = e["name"], e["args"]
    if args and isinstance(args[0], dict) and isinstance(args[0].get("fzConvert"), dict):
        return fz_convert_extend(e)
    # lib/develco.ts: m.* / m.numeric with Develco's defaults, overridden by the arguments
    if n in DEVELCO_PRESETS and len(args) <= 1 and all(isinstance(a, dict) for a in args):
        n, defaults = DEVELCO_PRESETS[n]
        args = [{**defaults, **(args[0] if args else {})}]
    if n in EXTEND_ARGS:
        try:
            return [generic_extend(n, args)]
        except Unsupported:
            if n not in NUMERIC_PRESETS:
                raise
    if n in NUMERIC_PRESETS:
        if len(args) > 1 or (args and not isinstance(args[0], dict)):
            raise Unsupported(f"{n} arguments")
        return [generic_extend("m.numeric", [{**NUMERIC_PRESETS[n], **(args[0] if args else {})}])]
    if n in VENDOR_EXTENDS and not args:
        return [VENDOR_EXTENDS[n]]
    handler = HANDLERS.get(n)
    if handler is not None:
        try:
            return handler(args)
        except NoMatch:
            pass
    raise Unsupported(f"extend {n}")


def fz_convert_extend(e: Extend) -> list[Fragment]:
    """`m.numeric({.., fzConvert})` & co: the extend without its converter, then a local one with
    the translated function (translations.fz_converts), as herdsman's `convert: fzConvert ?? ..`."""
    n, (a, *rest) = e["name"], e["args"]
    convert = FZ_CONVERTS.get(a["fzConvert"].get("fn", ""))
    cluster = a.get("cluster") or NUMERIC_PRESETS.get(n, {}).get("cluster")
    if convert is None or not cluster:
        raise Unsupported(f"{n} fzConvert")
    out: list[Any] = known_extend({**e, "args": [{k: v for k, v in a.items() if k != "fzConvert"}, *rest]})
    local = f'#{{ cluster: {q(cluster)}, types: ["attributeReport", "readResponse"], convert: {convert} }}'
    return [f"without_from_zigbee({out[0]})", *out[1:], f"extend(#{{ from_zigbee: [{local}] }})"]


def _check_tables() -> None:
    """A name handled by a table and a handler would silently take only one of the two."""
    for table in (EXTEND_ARGS, NUMERIC_PRESETS, VENDOR_EXTENDS, DEVELCO_PRESETS):
        both = set(table) & set(HANDLERS)
        if both:
            raise AssertionError(f"extends both in a table and registered: {sorted(both)}")


_check_tables()
