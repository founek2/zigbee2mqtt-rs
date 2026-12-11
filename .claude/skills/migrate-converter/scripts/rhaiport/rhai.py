"""Rhai literals."""

import json
from typing import Any


def q(s: object) -> str:
    """A Rhai string literal (control characters as \\u escapes: Rhai has no \\f / \\b)."""
    out = ['"']
    for c in str(s):
        if c in '"\\':
            out.append("\\" + c)
        elif c == "\n":
            out.append("\\n")
        elif c == "\t":
            out.append("\\t")
        elif c == "\r":
            out.append("\\r")
        elif ord(c) < 0x20:
            out.append(f"\\u{ord(c):04x}")
        else:
            out.append(c)
    out.append('"')
    return "".join(out)


def plain(v: Any) -> str:
    """A JSON value (number, bool, string, list of them) as the same Rhai literal."""
    return json.dumps(v)


def rhai_map(v: Any) -> str:
    """A JSON value as a Rhai literal (`#{ "key": .. }` maps)."""
    if isinstance(v, dict):
        return "#{ " + ", ".join(f"{json.dumps(k)}: {rhai_map(x)}" for k, x in v.items()) + " }"
    if isinstance(v, list):
        return "[" + ", ".join(rhai_map(x) for x in v) + "]"
    return json.dumps(v)


def fields(parts: list[str]) -> str:
    """`#{ a: 1, b: 2 }` of `key: value` strings."""
    return "#{ " + ", ".join(parts) + " }"


def call(fn: str, parts: list[str], empty: str = "") -> str:
    """`fn(#{ key: value, .. })`, or `fn(<empty>)` without parts."""
    return f"{fn}({fields(parts)})" if parts else f"{fn}({empty})"


def indent(text: str, n: int) -> str:
    """A (possibly multi-line) item indented for its place: the lines after the first."""
    return text.replace("\n", "\n" + " " * n)
