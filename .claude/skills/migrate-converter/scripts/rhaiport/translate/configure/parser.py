"""Walks the statements of a configure (or poll) function body: blocks (`for`, `try`, `if`) here,
single statements by the table of `statements`."""

import re
from typing import Any

from ...errors import Unsupported
from ...js import block, collapse, js_obj, paren_end, statement_end
from ...rhai import q
from ..conditions import device_condition
from .requests import nested, opt, request_options
from .statements import STATEMENTS

# request options defined at the top of a device file
FILE_OPTIONS = {"manuSinope": {"manufacturerCode": 0x119C}}  # sinope.ts

# what a statement sees of the statements before it: endpoints by variable (`ep` -> 1 or None),
# lists (`@binds`) and request options (`%options`) by `const` name
Env = dict[str, Any]


class Configure:
    """The `zcl::*` steps of a function body (`lines`), and `device.type = ..` (`device_type`)."""

    def __init__(self) -> None:
        self.lines: list[str] = []
        self.device_type: str | None = None

    def ep(self, expr: str, env: Env) -> int | None:
        """The endpoint of an expression; None for the first endpoint, or the one with an input
        cluster: what a request without an endpoint goes to."""
        expr = expr.strip()
        if expr == "device.endpoints[0]" or re.fullmatch(
            r'device\.endpoints\.find\(\(e\) => e\.supportsInputCluster\("\w+"\)\)', expr
        ):
            return None
        m = re.fullmatch(r"device\.getEndpoint\((\w+)\)", expr)
        if m:
            v = m.group(1)
            return int(str(env.get(v, v)), 0)
        if expr in env:
            return None if env[expr] is None else int(str(env[expr]), 0)
        raise Unsupported(f"endpoint {expr}")

    def if_chain_end(self, s: str) -> int:
        """The length of `if (..) {..} else if (..) {..} .. else {..}` at the start of `s`."""
        i = 0
        while True:
            j = paren_end(s, i + 3)
            after = s[j + 1 :].lstrip()
            _, end = block(after, 0)
            i = len(s) - len(after) + end
            tail = s[i:].lstrip()
            if re.match(r"else if \(", tail):
                i = len(s) - len(tail) + 5
            elif re.match(r"else \{", tail):
                _, end = block(tail, 5)
                return len(s) - len(tail) + end
            else:
                return i

    def sub(self, body: str, env: Env, optional: bool = False) -> "Configure":
        """The steps of a nested body."""
        c = Configure()
        c.stmts(body, env, optional)
        return c

    def stmts(self, body: str, env: Env, optional: bool = False) -> None:
        i = 0
        body = re.sub(r"/\*.*?\*/", "", body, flags=re.S)
        while i < len(body):
            rest = body[i:].lstrip()
            if not rest:
                break
            i = len(body) - len(rest)
            if rest.startswith("//"):
                i = body.index("\n", i) + 1 if "\n" in body[i:] else len(body)
                continue
            i += self.compound(rest, env, optional)

    def compound(self, rest: str, env: Env, optional: bool) -> int:
        """Translates the statement at the start of `rest`; returns its length."""
        m = re.match(r"for \(const (\w+) of \[([^\]]*)\]\) \{", rest)
        if m:
            inner, end = block(rest, m.end() - 1)
            for v in re.findall(r"\d+", m.group(2)):
                self.stmts(inner, {**env, m.group(1): v}, optional)
            return end
        m = re.match(r"try \{", rest)
        if m:
            return self.try_catch(rest, m, env, optional)
        m = re.match(
            r'if \(device\.powerSource === "Unknown"\) \{\s*device\.powerSource = "([^"]+)";\s*device\.save\(\);\s*\}',
            rest,
        )
        if m:
            self.lines.append(f"zcl::set_power_source_when_unknown({q(m.group(1))})")
            return m.end()
        m = re.match(
            r'if \((\w+)\.binds\.some\(\(b\) => b\.cluster\.name === "(\w+)"\)\) \{\s*await \1\.unbind\("\2", coordinatorEndpoint\);\s*\}',
            rest,
        )
        if m:
            # herdsman's unbind checks the binding to the coordinator itself, as does the action
            self.add(f"zcl::unbind_if_bound({q(m.group(2))}{opt(self.ep(m.group(1), env))})", optional)
            return m.end()
        if re.match(r"if \((?!device\.getEndpoint)", rest):
            return self.if_device(rest, env, optional)
        # `if (device.getEndpoint(2))`, or with the variable of a `for` over endpoint IDs
        m = re.match(r"if \(device\.getEndpoint\((\w+)\)\) ?", rest)
        if m and str(env.get(m.group(1), m.group(1))).isdigit():
            if rest[m.end() :].startswith("{"):
                body, stmt_end = block(rest, m.end())
            else:
                stmt_end = statement_end(rest, m.end())
                body = rest[m.end() : stmt_end]
            sub = self.sub(body, env, optional)
            self.lines.append(nested(f"zcl::for_endpoints([{env.get(m.group(1), m.group(1))}], ", [sub.lines]))
            return stmt_end
        end = statement_end(rest, 0)
        # object literals spanning lines
        while rest[:end].count("{") > rest[:end].count("}"):
            end = statement_end(rest, end)
        self.statement(collapse(rest[: end - 1]).strip(), env, optional)
        return end

    def try_catch(self, rest: str, m: re.Match, env: Env, optional: bool) -> int:
        """`try { ..steps } catch { ..fallback }`: the first failure skips the remaining steps and
        runs the fallback (a catch that only logs or comments is empty)."""
        inner, end = block(rest, m.end() - 1)
        steps = self.sub(inner, env)
        after = rest[end:].lstrip()
        cm = re.match(r"catch(?: \(\w+\))? \{", after)
        if not cm:
            raise Unsupported("try without catch")
        cinner, cend = block(after, cm.end() - 1)
        fallback = self.sub(cinner, env)
        if fallback.lines:
            self.add(nested("zcl::attempt(", [steps.lines, fallback.lines]), optional)
        elif len(steps.lines) == 1:
            self.add(steps.lines[0], True)
        elif steps.lines:
            self.add(nested("zcl::attempt(", [steps.lines]), optional)
        return end + (len(rest[end:]) - len(after)) + cend

    def if_device(self, rest: str, env: Env, optional: bool) -> int:
        """`if (<device predicate>) { .. } else { .. }` (or `else if ..`)."""
        j = paren_end(rest, 3)
        cond = rest[4:j]
        after = rest[j + 1 :].lstrip()
        inner, end = block(after, 0)
        consumed = (len(rest) - len(after)) + end
        yes = self.sub(inner, dict(env), optional)
        no = Configure()
        tail = rest[consumed:].lstrip()
        em = re.match(r"else \{", tail)
        if em:
            einner, eend = block(tail, em.end() - 1)
            no.stmts(einner, dict(env), optional)
            consumed = (len(rest) - len(tail)) + eend
        elif re.match(r"else if \(", tail):
            # `else if (..) {..}`: the else branch is the rest of the chain
            chain = 5 + self.if_chain_end(tail[5:])
            no.stmts(tail[5:chain], dict(env), optional)
            consumed = (len(rest) - len(tail)) + chain
        self.lines.append(nested(f"zcl::if_device({device_condition('(device) => ' + cond)}, ", [yes.lines, no.lines]))
        return consumed

    def list_arg(self, arg: str, env: Env) -> list:
        if arg.startswith("["):
            return js_obj(arg)
        if "@" + arg in env:
            return env["@" + arg]
        raise Unsupported(f"configure: list {arg}")

    def options(self, arg: str | None, env: Env) -> dict:
        """herdsman's request options: a literal or a `const` named before."""
        if not arg:
            return {}
        if arg.startswith("{"):
            return request_options(arg)
        if "%" + arg in env:
            return env["%" + arg]
        if arg in FILE_OPTIONS:
            return FILE_OPTIONS[arg]
        raise Unsupported(f"configure: options {arg}")

    def add(self, line: str, optional: bool) -> None:
        wrap = optional and not line.startswith("zcl::optional(")
        self.lines.append(f"zcl::optional({line})" if wrap else line)

    def statement(self, s: str, env: Env, optional: bool) -> None:
        for pattern, when, handler in STATEMENTS:
            m = pattern.fullmatch(s)
            if m and (when is None or when(m)):
                handler(self, m, env, optional)
                return
        raise Unsupported(f"configure: {s[:100]}")
