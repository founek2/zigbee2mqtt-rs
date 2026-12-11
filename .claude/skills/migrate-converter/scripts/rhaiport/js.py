"""Reading herdsman's JavaScript as the dump has it (compiled TypeScript, as text)."""

import json
import re

from .errors import Unsupported

# herdsman's `constants.repInterval`
REP_INTERVAL = {
    "HOUR": 3600,
    "MAX": 65000,
    "MINUTE": 60,
    "MINUTES_5": 300,
    "MINUTES_10": 600,
    "MINUTES_15": 900,
    "MINUTES_30": 1800,
    "SECONDS_10": 10,
    "SECONDS_5": 5,
}


def normalize(src: str) -> str:
    """`//` comments dropped, whitespace collapsed: how hand translations are keyed."""
    src = re.sub(r"//[^\n]*", "", src)
    return re.sub(r"\s+", " ", src).strip()


def collapse(src: str) -> str:
    """Whitespace collapsed (comments kept)."""
    return re.sub(r"\s+", " ", src)


def split_top(s: str, sep: str) -> list[str]:
    """Splits at `sep` outside parentheses / brackets."""
    out, depth, cur, i = [], 0, "", 0
    while i < len(s):
        if s.startswith(sep, i) and depth == 0:
            out.append(cur)
            cur, i = "", i + len(sep)
            continue
        c = s[i]
        depth += (c in "([" and 1) or (-1 if c in ")]" else 0)
        cur += c
        i += 1
    return [*out, cur]


def statement_end(s: str, start: int) -> int:
    """The index after the `;` ending the statement at `start` (unparsed: the definition is skipped)."""
    end = s.find(";", start)
    if end < 0:
        raise Unsupported(f"configure: no statement end in {collapse(s[start : start + 60])!r}")
    return end + 1


def block(s: str, open_idx: int) -> tuple[str, int]:
    """The body of the `{..}` block opening at `open_idx`, and the index after its `}`."""
    depth = 0
    for j in range(open_idx, len(s)):
        if s[j] == "{":
            depth += 1
        elif s[j] == "}":
            depth -= 1
            if depth == 0:
                return s[open_idx + 1 : j], j + 1
    raise Unsupported("unbalanced block")


def paren_end(s: str, open_idx: int) -> int:
    """The index of the `)` closing the parenthesis at `open_idx`."""
    depth, j = 0, open_idx
    while True:
        depth += {"(": 1, ")": -1}.get(s[j], 0)
        if depth == 0:
            return j
        j += 1


def js_obj(s: str):
    """A small JS object / array literal of numbers / strings -> dict / list (with herdsman's
    `constants.repInterval.*` and hex numbers)."""
    s = re.sub(
        r"constants(?:_1)?\.repInterval\.(\w+)", lambda m: str(REP_INTERVAL.get(m.group(1), m.group(0))), s.strip()
    )
    s = re.sub(r"\b0x([0-9a-fA-F]+)\b", lambda m: str(int(m.group(1), 16)), s)
    s = re.sub(r"([{,]\s*)(\w+)\s*:", r'\1"\2":', s)
    s = re.sub(r",\s*([}\]])", r"\1", s)
    try:
        return json.loads(s)
    except json.JSONDecodeError as e:
        raise Unsupported(f"object literal {s[:60]}") from e
