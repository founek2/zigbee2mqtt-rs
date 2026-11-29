"""Writes devices/tuya/<model>.rhai from tuya_defs.json (dump.js). Anything it does not know
raises Unsupported, and the definition is left for a hand port. compare.py verifies the output.

    python3 emit.py MODEL...                   # these definitions
    python3 emit.py --batch KIND [dp]          # every definition of a kind (switch, light, cover,
                                               # climate, lock, fan, sensor/other); dp: datapoint ones

Prints {"ok": [models written], "skipped": [[model, reason]]}. TUYA_DEFS names the dump
(default ./tuya_defs.json). Needs NODE_PATH (hc-setup.sh) for the expose presets.
"""
import json, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from expose import expose  # noqa: E402

ROOT = os.path.abspath(os.path.join(HERE, *[".."] * 5))
DEFS = os.environ.get("TUYA_DEFS", "tuya_defs.json")


class Unsupported(Exception):
    pass


def q(s):
    return json.dumps(s, ensure_ascii=False)


# --- converters ---------------------------------------------------------------------------------
FZ = {"fz.on_off": "fz::on_off()", "fz.electrical_measurement": "fz::electrical_measurement()",
      "fz.metering": "fz::metering()", "fz.ignore_basic_report": None, "fz.ignore_temperature_report": None,

      "tuya.fz.power_outage_memory": "tuya::fz_power_outage_memory()",
      "tuya.fz.switch_type": "tuya::fz_switch_type()",
      "tuya.fz.power_on_behavior_1": "tuya::fz_power_on_behavior_1()",
      "tuya.fz.power_on_behavior_2": "tuya::fz_power_on_behavior_2()",
      "tuya.fz.indicator_mode": "tuya::fz_indicator_mode()",
      "tuya.fz.relay_din_led_indicator": "tuya::fz_relay_din_led_indicator()",
      "fz.on_off_skip_duplicate_transaction": "fz::on_off_skip_duplicate_transaction()",
      "fz.power_on_behavior": "fz::power_on_behavior()", "fz.battery": "fz::battery()"}
TZ = {"tz.on_off": "tz::on_off()", "tuya.tz.power_on_behavior_1": "tuya::tz_power_on_behavior_1()",
      "tuya.tz.switch_type": "tuya::tz_switch_type()",
      "tuya.tz.power_on_behavior_2": "tuya::tz_power_on_behavior_2()",
      "tuya.tz.do_not_disturb": "tuya::tz_do_not_disturb()",
      "tuya.tz.backlight_indicator_mode_1": "tuya::tz_backlight_indicator_mode_1()",
      "tuya.tz.backlight_indicator_mode_2": "tuya::tz_backlight_indicator_mode_2()",
      "tuya.tz.relay_din_led_indicator": "tuya::tz_relay_din_led_indicator()",
      "tz.power_on_behavior": "tz::power_on_behavior()"}


# local converters of devices/tuya.ts, recognised by their source
LOCAL = [("scene_${msg.endpoint.ID}", "fz::", "tuya::fz_ts0726_action()"),
         ("53280", "tz::", "tuya::tz_ts0726_switch_mode()"),
         # tzLocal.TS0505B_1_transitionFixesOnOffBrightness; {LIGHT_META}: the definition's light meta
         ("Workaround for issue 1: patch transition", "tz::",
          "tz::light_onoff_brightness(#{ transition_fix: true{LIGHT_META} })")]


def conv(name, table):
    if name.startswith("LOCAL:"):
        src = json.loads(name[6:]).get("src", "")
        kind = "fz::" if table is FZ else "tz::"
        for needle, k, rhai in LOCAL:
            if needle in src and k == kind:
                return rhai
        raise Unsupported(f"local converter {name[6:90]}")
    if name not in table:
        raise Unsupported(f"converter {name}")
    return table[name]


# --- predicates ---------------------------------------------------------------------------------
def predicate(fn):
    """`(m) => [..].includes(m)` / `!..` / `m === ".."` -> #{ if_manufacturer / unless_manufacturer }"""
    src = re.sub(r"\s+", " ", fn)
    m = re.fullmatch(r"\(?(\w+)\)? => (!?)\[([^\]]*)\]\.includes\(\1\)", src)
    if m:
        names = re.findall(r'"([^"]+)"', m.group(3))
        key = "unless_manufacturer" if m.group(2) else "if_manufacturer"
        return f"#{{ {key}: [{', '.join(q(n) for n in names)}] }}"
    m = re.fullmatch(r'\(?(\w+)\)? => \1 (===|!==) "([^"]+)"', src)
    if m:
        key = "unless_manufacturer" if m.group(2) == "!==" else "if_manufacturer"
        return f"#{{ {key}: [{q(m.group(3))}] }}"
    raise Unsupported(f"predicate {src[:80]}")


def split_top(s, sep):
    """Splits at `sep` outside parentheses / brackets."""
    out, depth, cur, i = [], 0, "", 0
    while i < len(s):
        if s.startswith(sep, i) and depth == 0:
            out.append(cur)
            cur, i = "", i + len(sep)
            continue
        c = s[i]
        depth += c in "([" and 1 or (-1 if c in ")]" else 0)
        cur += c
        i += 1
    return out + [cur]


def includes_clause(term):
    m = re.fullmatch(r"\[([^\]]*)\]\.includes\(device\.(manufacturerName|applicationVersion|softwareBuildID)\)", term.strip())
    if not m:
        raise Unsupported(f"device predicate term {term[:60]}")
    key = {"manufacturerName": "manufacturer_name", "applicationVersion": "app_version",
           "softwareBuildID": "sw_build_id"}[m.group(2)]
    return key, [json.loads(x) for x in re.findall(r'"(?:[^"\\]|\\.)*"|\d+', m.group(1))]


def device_condition(fn):
    """`(device) => [..].includes(device.x) && .. || ..` -> a device condition map"""
    src = re.sub(r"\s+", " ", fn)
    body = re.sub(r"^\(?device\)? => ", "", src).strip()
    if body.startswith("(") and body.endswith(")") and len(split_top(body, " || ")) == 1 and body.count("(") == 1:
        body = body[1:-1]
    maps = []
    for term in split_top(body, " || "):
        t = term.strip()
        if t.startswith("(") and t.endswith(")"):
            t = t[1:-1]
        parts = [includes_clause(p) for p in split_top(t, " && ")]
        fields = {}
        for k, v in parts:
            fields.setdefault(k, []).extend(v)
        entries = [f"{k}: {json.dumps(v)}" for k, v in fields.items()]
        if len(parts) > 1:
            entries.append("all: true")
        maps.append("#{ " + ", ".join(entries) + " }")
    if len(maps) == 1:
        return maps[0]
    # a plain OR of single-field terms is one map (any field matches)
    return "#{ any: [" + ", ".join(maps) + "] }"


def entity_manufacturer_condition(fn):
    """`(e) => e.getDevice().manufacturerName === "a" || ...` -> a device condition map"""
    src = re.sub(r"//[^\n]*", "", fn)
    src = re.sub(r"\s+", " ", src).strip()
    body = re.sub(r"^\(?e\)? => ", "", src)
    names = []
    for term in split_top(body, " || "):
        m = re.fullmatch(r'e\.getDevice\(\)\.manufacturerName === "([^"]+)"', term.strip())
        if not m:
            raise Unsupported(f"meta predicate term {term[:60]}")
        names.append(m.group(1))
    return "#{ manufacturer_name: " + json.dumps(names) + " }"


def value(v):
    if isinstance(v, dict) and "fn" in v:
        return predicate(v["fn"])
    return json.dumps(v)


# --- extends ------------------------------------------------------------------------------------
ONOFF_KEYS = {"endpoints": "endpoints", "onOffCountdown": "on_off_countdown", "switchType": "switch_type",
              "indicatorMode": "indicator_mode", "backlightModeOffOn": "backlight_mode_off_on",
              "powerOnBehavior2": "power_on_behavior2", "powerOutageMemory": "power_outage_memory",
              "childLock": "child_lock", "inchingSwitch": "inching_switch",
              "backlightModeOffNormalInverted": "backlight_mode_off_normal_inverted",
              "electricalMeasurements": "electrical_measurements", "switchMode": "switch_mode",
              "indicatorModeNoneRelayPos": "indicator_mode_none_relay_pos",
              "backlightModeLowMediumHigh": "backlight_mode_low_medium_high",
              "switchTypeButton": "switch_type_button", "powerOnBehavior3": "power_on_behavior3",
              "powerOnBehavior": "power_on_behavior", "switchTypeCurtain": "switch_type_curtain"}


def tuya_on_off(args):
    a = args[0] if args else {}
    parts = []
    for k, v in a.items():
        if k == "electricalMeasurementsFzConverter":
            if "TS011F" not in json.dumps(v) and "electrical_measurement.convert" not in json.dumps(v):
                raise Unsupported("electricalMeasurementsFzConverter")
            continue
        if k not in ONOFF_KEYS:
            raise Unsupported(f"tuyaOnOff {k}")
        parts.append(f"{ONOFF_KEYS[k]}: {value(v)}")
    if "electricalMeasurementsFzConverter" in a:
        parts = [p if not p.startswith("electrical_measurements:") else 'electrical_measurements: "ts011f"' for p in parts]
    return "tuya::on_off(#{ " + ", ".join(parts) + " })" if parts else "tuya::on_off(#{})"


def tuya_base(args):
    a = args[0] if args else {}
    keys = {"bindBasicOnConfigure": "bind_basic_on_configure", "forceTimeUpdates": "force_time_updates",
            "queryOnConfigure": "query_on_configure", "timeStart": "time_start"}
    parts = []
    for k, v in a.items():
        if k == "dp":
            continue
        if k not in keys:
            raise Unsupported(f"tuyaBase {k}")
        parts.append(f"{keys[k]}: {json.dumps(v)}")
    return "tuya::base(#{ " + ", ".join(parts) + " })" if parts else "tuya::base()"


def endpoints_list(eps):
    return "[" + ", ".join(f"[{q(k)}, {v}]" for k, v in eps.items()) + "]"


def m_on_off(args):
    a = args[0] if args else {}
    parts = []
    for k, v in a.items():
        if k == "powerOnBehavior":
            parts.append(f"power_on_behavior: {json.dumps(v)}")
        elif k == "endpointNames":
            parts.append(f"endpoint_names: {json.dumps(v)}")
        else:
            raise Unsupported(f"m.onOff {k}")
    return "on_off(#{ " + ", ".join(parts) + " })" if parts else "on_off()"


def m_enum_lookup(args):
    a = args[0]
    parts = [f"name: {q(a['name'])}",
             "lookup: [" + ", ".join(f"[{q(k)}, {v}]" for k, v in a["lookup"].items()) + "]",
             f"cluster: {q(a['cluster'])}"]
    at = a["attribute"]
    parts.append(f"attribute: #{{ id: {at['ID']}, type: {at['type']} }}" if isinstance(at, dict) else f"attribute: {q(at)}")
    parts.append(f"description: {q(a['description'])}")
    for k, v in a.items():
        if k in ("name", "lookup", "cluster", "attribute", "description"):
            continue
        if k == "zigbeeCommandOptions" and set(v) == {"manufacturerCode"}:
            parts.append(f"manufacturer_code: {v['manufacturerCode']}")
        elif k == "endpointName":
            parts.append(f"endpoint_name: {q(v)}")
        elif k == "entityCategory":
            parts.append(f"entity_category: {q(v)}")
        elif k == "access":
            parts.append(f"access: access::{v}")
        else:
            raise Unsupported(f"m.enumLookup {k}")
    return "enum_lookup(#{ " + ", ".join(parts) + " })"


def light_args(a, tuya):
    parts = []
    for k, v in a.items():
        if k == "colorTemp":
            inner = []
            if "range" in v:
                inner.append(f"range: {json.dumps(v['range'])}")
            if "startup" in v:
                inner.append(f"startup: {json.dumps(v['startup'])}")
            if set(v) - {"range", "startup"}:
                raise Unsupported(f"light colorTemp {sorted(v)}")
            parts.append("color_temp: #{ " + ", ".join(inner) + " }")
        elif k == "color":
            if isinstance(v, bool):
                parts.append(f"color: {json.dumps(v)}")
            else:
                keys = {"modes": "modes", "applyRedFix": "apply_red_fix", "enhancedHue": "enhanced_hue"}
                if set(v) - set(keys):
                    raise Unsupported(f"light color {sorted(v)}")
                parts.append("color: #{ " + ", ".join(f"{keys[x]}: {json.dumps(y)}" for x, y in v.items()) + " }")
        elif k == "minBrightness" and tuya:
            parts.append(f"min_brightness: {json.dumps(v)}")
        elif isinstance(v, dict) and "condition" in v:
            snake = re.sub(r"([A-Z0-9])", lambda m: "_" + m.group(1).lower(), k)
            parts.append(f"{snake}: {v['condition']}")
        elif k in ("effect", "configureReporting", "moveToLevelWithOnOffDisable", "doNotDisturb", "colorPowerOnBehavior",
                   "turnsOffAtBrightness1", "noOffTransitionWhenOff", "powerOnBehavior") or (k == "switchType" and tuya):
            snake = re.sub(r"([A-Z0-9])", lambda m: "_" + m.group(1).lower(), k)
            parts.append(f"{snake}: {json.dumps(v)}")
        else:
            raise Unsupported(f"{'tuyaLight' if tuya else 'm.light'} {k}")
    fn = "tuya::light" if tuya else "light"
    return f"{fn}(#{{ {', '.join(parts)} }})" if parts else f"{fn}()"


def extend(e):
    n, args = e["name"], e["args"]
    if n == "tuya.tuyaBase":
        return [tuya_base(args)]
    if n == "tuya.tuyaOnOff":
        return [tuya_on_off(args)]
    if n in ("tuya.tuyaLight", "m.light"):
        return [light_args(args[0] if args else {}, n == "tuya.tuyaLight")]
    if n == "m.deviceEndpoints":
        a = args[0]
        extra = ""
        if "multiEndpointSkip" in a:
            extra = f", multi_endpoint_skip: {json.dumps(a['multiEndpointSkip'])}"
        if set(a) - {"endpoints", "multiEndpointSkip"}:
            raise Unsupported("deviceEndpoints args")
        return [f"device_endpoints(#{{ endpoints: {endpoints_list(a['endpoints'])}{extra} }})"]
    if n == "m.identify":
        a = args[0] if args else {}
        return ["identify(#{ is_sleepy: true })" if a.get("isSleepy") else "identify()"]
    if n == "m.forcePowerSource":
        return [f"force_power_source({q(args[0]['powerSource'])})"]
    if n == "m.onOff":
        return [m_on_off(args)]
    if n == "m.battery" and not args:
        return ["battery()"]
    if n == "m.electricityMeter" and not args:
        return ["electricity_meter()"]
    if n == "m.enumLookup":
        return [m_enum_lookup(args)]
    if n == "tuya.electricityMeasurementPoll":
        a = args[0] if args else {}
        parts = []
        for k, key in (("electricalMeasurement", "electrical_measurement"), ("metering", "metering")):
            if k in a:
                v = a[k]
                parts.append(f"{key}: {device_condition(v['fn']) if isinstance(v, dict) else json.dumps(v)}")
        if set(a) - {"electricalMeasurement", "metering"}:
            raise Unsupported("electricityMeasurementPoll args")
        return ["tuya::electricity_measurement_poll(#{ " + ", ".join(parts) + " })" if parts else "tuya::electricity_measurement_poll()"]
    if n == "tuya.tuyaMagicPacket":
        return ["tuya::magic_packet()"]
    raise Unsupported(f"extend {n}")


# --- configure ----------------------------------------------------------------------------------
REPORTING = {"onOff": ("genOnOff", "onOff", 0, 3600, 0), "rmsVoltage": ("haElectricalMeasurement", "rmsVoltage", 5, 3600, 1),
             "rmsCurrent": ("haElectricalMeasurement", "rmsCurrent", 5, 3600, 1),
             "activePower": ("haElectricalMeasurement", "activePower", 5, 3600, 1),
             "currentSummDelivered": ("seMetering", "currentSummDelivered", 5, 3600, 257),
             "brightness": ("genLevelCtrl", "currentLevel", 1, 3600, 1)}
MAGIC = 'zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe]))'


def js_obj(s):
    """A small JS object literal of numbers / strings -> dict."""
    s = re.sub(r"(\w+)\s*:", r'"\1":', s.strip())
    s = re.sub(r",\s*([}\]])", r"\1", s)
    try:
        return json.loads(s)
    except json.JSONDecodeError as e:
        raise Unsupported(f"object literal {s[:60]}") from e


def opt(ep):
    return "" if ep is None else f", #{{ endpoint: {ep} }}"


class Configure:
    def __init__(self):
        self.lines, self.device_type = [], None

    def ep(self, expr, env):
        expr = expr.strip()
        if expr == "device.endpoints[0]":
            return None
        m = re.fullmatch(r"device\.getEndpoint\((\w+)\)", expr)
        if m:
            v = m.group(1)
            return int(env.get(v, v))
        if expr in env:
            return int(env[expr])
        raise Unsupported(f"endpoint {expr}")

    def stmts(self, body, env, optional=False):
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
            m = re.match(r"for \(const (\w+) of \[([^\]]*)\]\) \{", rest)
            if m:
                inner, end = self.block(rest, m.end() - 1)
                for v in re.findall(r"\d+", m.group(2)):
                    self.stmts(inner, {**env, m.group(1): v}, optional)
                i += end
                continue
            m = re.match(r"try \{", rest)
            if m:
                inner, end = self.block(rest, m.end() - 1)
                self.stmts(inner, env, True)
                after = rest[end:].lstrip()
                cm = re.match(r"catch(?: \(\w+\))? \{", after)
                if not cm:
                    raise Unsupported("try without catch")
                cinner, cend = self.block(after, cm.end() - 1)
                if cinner.strip() and not all(l.strip().startswith("//") for l in cinner.strip().split("\n")):
                    raise Unsupported("non-empty catch")
                i += end + (len(rest[end:]) - len(after)) + cend
                continue
            m = re.match(r"if \((?!device\.getEndpoint)", rest)
            if m:
                # if (<device predicate>) { .. } else { .. }
                depth, j = 0, 3
                while True:
                    depth += {"(": 1, ")": -1}.get(rest[j], 0)
                    if depth == 0:
                        break
                    j += 1
                cond = rest[4:j]
                after = rest[j + 1:].lstrip()
                inner, end = self.block(after, 0)
                consumed = (len(rest) - len(after)) + end
                yes = Configure()
                yes.stmts(inner, dict(env), optional)
                no = Configure()
                tail = rest[consumed:].lstrip()
                em = re.match(r"else \{", tail)
                if em:
                    einner, eend = self.block(tail, em.end() - 1)
                    no.stmts(einner, dict(env), optional)
                    consumed = (len(rest) - len(tail)) + eend
                self.lines.append(f"zcl::if_device({device_condition('(device) => ' + cond)}, [{', '.join(yes.lines)}], [{', '.join(no.lines)}])")
                i += consumed
                continue
            m = re.match(r"if \(device\.getEndpoint\((\d+)\)\) ?", rest)
            if m:
                stmt_end = rest.index(";", m.end()) + 1
                sub = Configure()
                sub.stmts(rest[m.end():stmt_end], env, optional)
                self.lines.append(f"zcl::for_endpoints([{m.group(1)}], [{', '.join(sub.lines)}])")
                i += stmt_end
                continue
            end = rest.index(";") + 1
            # object literals spanning lines
            while rest[:end].count("{") > rest[:end].count("}"):
                end = rest.index(";", end) + 1
            self.statement(re.sub(r"\s+", " ", rest[:end - 1]).strip(), env, optional)
            i += end

    def block(self, s, open_idx):
        depth = 0
        for j in range(open_idx, len(s)):
            if s[j] == "{":
                depth += 1
            elif s[j] == "}":
                depth -= 1
                if depth == 0:
                    return s[open_idx + 1:j], j + 1
        raise Unsupported("unbalanced block")

    def add(self, line, optional):
        self.lines.append(f"zcl::optional({line})" if optional else line)

    def statement(self, s, env, optional):
        m = re.fullmatch(r'await utils\.ignoreUnsupportedAttribute\(async \(\) => \{ (.+?); \}, "[^"]*"\)', s)
        if m:
            # only UNSUPPORTED_ATTRIBUTE is ignored in herdsman; here any failure
            return self.statement(m.group(1), env, True)
        if s == "await tuya.configureMagicPacket(device, coordinatorEndpoint)":
            return self.lines.append(MAGIC)
        if s in ("device.save()", "") or s.startswith("logger_1.logger."):
            return
        m = re.fullmatch(r"const (\w+) = device\.getEndpoint\((\w+)\)", s)
        if m:
            env[m.group(1)] = env.get(m.group(2), m.group(2))
            return
        m = re.fullmatch(r"await reporting\.bind\((.+?), coordinatorEndpoint, \[([^\]]*)\]\)", s)
        if m:
            ep = self.ep(m.group(1), env)
            for c in re.findall(r'"([^"]+)"', m.group(2)):
                self.add(f"zcl::bind({q(c)}{opt(ep)})", optional)
            return
        m = re.fullmatch(r"await reporting\.(\w+)\((.+?)(?:, (\{[^}]*\}))?\)", s)
        if m and m.group(1) in REPORTING:
            cl, attr, mn, mx, ch = REPORTING[m.group(1)]
            o = js_obj(m.group(3)) if m.group(3) else {}
            mn, mx, ch = o.get("min", mn), o.get("max", mx), o.get("change", ch)
            ep = self.ep(m.group(2), env)
            return self.add(f"zcl::report({q(cl)}, {q(attr)}, {mn}, {mx}, {ch}{opt(ep)})", optional)
        m = re.fullmatch(r"(?:await )?(.+?)\.saveClusterAttributeKeyValue\(\"(\w+)\", (\{.*\})\)", s)
        if m:
            ep = self.ep(m.group(1), env)
            o = js_obj(m.group(3))
            return self.lines.append(f"zcl::save_attributes({q(m.group(2))}, #{{ {', '.join(f'{k}: {v}' for k, v in o.items())} }}, #{{ endpoint: {ep} }})")
        m = re.fullmatch(r"await (.+?)\.read\(\"(\w+)\", \[([^\]]*)\]\)", s)
        if m:
            ep = self.ep(m.group(1), env)
            attrs = ", ".join(a.strip() for a in m.group(3).split(","))
            return self.add(f"zcl::read({q(m.group(2))}, [{attrs}]{opt(ep)})", optional)
        m = re.fullmatch(r'device\.powerSource = "([^"]+)"', s)
        if m:
            return self.lines.append(f"zcl::set_power_source({q(m.group(1))})")
        m = re.fullmatch(r'device\.type = "(\w+)"', s)
        if m:
            self.device_type = m.group(1)
            return
        m = re.fullmatch(r'utils\.attachOutputCluster\(device, (.+?), "(\w+)"\)', s)
        if m:
            return self.lines.append(f"zcl::attach_output_cluster({q(m.group(2))}, #{{ endpoint: {self.ep(m.group(1), env)} }})")
        raise Unsupported(f"configure: {s[:100]}")


def configure(src):
    c = Configure()
    if src is None:
        return c
    if isinstance(src, list):
        for f in src:
            if "configureMagicPacket" in f and "ignoreUnsupportedAttribute" in f:
                c.lines.append(MAGIC)
            else:
                raise Unsupported("configure array")
        return c
    m = re.match(r"(?:async )?\(device, coordinatorEndpoint(?:, \w+)?\) => \{", src)
    if not m:
        raise Unsupported("configure form")
    body = src[m.end():src.rindex("}")]
    c.stmts(body, {})
    return c


# --- definition ---------------------------------------------------------------------------------
def fingerprint(f):
    keys = {"modelID": "model_id", "manufacturerName": "manufacturer_name", "applicationVersion": "app_version",
            "priority": "priority", "softwareBuildID": "sw_build_id"}
    if set(f) - set(keys):
        raise Unsupported(f"fingerprint {sorted(set(f) - set(keys))}")
    return "#{ " + ", ".join(f"{keys[k]}: {json.dumps(v)}" for k, v in f.items()) + " }"


def endpoint_fn(src):
    m = re.fullmatch(r"\(?\w*\)? => \((\{[^}]*\})\)", re.sub(r"\s+", " ", src.strip()))
    if m:
        return js_obj(m.group(1))
    m = re.search(r"return (\{[^}]*\});?\s*\}?\s*$", src.strip())
    if not m or "if" in src or "?" in src:
        raise Unsupported("endpoint function")
    return js_obj(m.group(1))


def emit(d):
    if d["on_event"]:
        raise Unsupported("onEvent")
    if d["options"]:
        raise Unsupported("options")
    meta = d["meta"] or {}
    notes = []
    if meta.get("disableDefaultResponse"):
        notes.append("meta.disableDefaultResponse is not reproduced: commands are sent without that flag.")
    light_meta = {k: meta[k] for k in ("applyRedFix", "moveToLevelWithOnOffDisable", "noOffTransitionWhenOff") if k in meta}
    if set(meta) - {"multiEndpoint", "multiEndpointSkip", "disableDefaultResponse"} - set(light_meta):
        raise Unsupported(f"meta {sorted(set(meta))}")
    if light_meta:
        for k, v in list(light_meta.items()):
            if isinstance(v, dict) and "fn" in v and k == "moveToLevelWithOnOffDisable":
                light_meta[k] = {"condition": entity_manufacturer_condition(v["fn"])}
            elif not isinstance(v, bool):
                raise Unsupported(f"meta function {k}")
        lights = [e for e in d["extend"] if e["name"] in ("tuya.tuyaLight", "m.light")]
        if len(lights) != 1:
            raise Unsupported(f"meta {sorted(light_meta)} without one light extend")
        a = dict(lights[0]["args"][0]) if lights[0]["args"] else {}
        for k, v in light_meta.items():
            if k == "applyRedFix":
                if "color" in a and a["color"]:
                    c = {} if a["color"] is True else dict(a["color"])
                    c["applyRedFix"] = v
                    a["color"] = c
            else:
                a[k] = v
        lights[0]["args"] = [a]
    exts = [x for e in d["extend"] for x in extend(e)]
    fz = [x for x in (conv(n, FZ) for n in d["from_zigbee"]) if x]
    tz = [conv(n, TZ) for n in d["to_zigbee"]]
    lm = ""
    for k in ("moveToLevelWithOnOffDisable", "noOffTransitionWhenOff"):
        v = light_meta.get(k)
        snake = re.sub(r"([A-Z0-9])", lambda m: "_" + m.group(1).lower(), k)
        if isinstance(v, dict):
            lm += f", {snake}: {v['condition']}"
        elif v:
            lm += f", {snake}: true"
    tz = [t.replace("{LIGHT_META}", lm) for t in tz]
    cfg = configure(d["configure"])
    if isinstance(d["exposes"], dict):
        raise Unsupported("exposes function")
    L = [f"// {d['vendor']} {d['model']} — {d['description']}",
         f"// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, {q(d['model'])})."]
    L += [f"// {n}" for n in notes] + ["", "device(#{"]
    if d["zigbee_model"]:
        L.append(f"    zigbee_model: [{', '.join(q(z) for z in d['zigbee_model'])}],")
    if d["fingerprint"]:
        L += ["    fingerprint: ["] + [f"        {fingerprint(f)}," for f in d["fingerprint"]] + ["    ],"]
    L += [f"    model: {q(d['model'])},", f"    vendor: {q(d['vendor'])},", f"    description: {q(d['description'])},"]
    if d["white_label"]:
        L.append("    white_label: [")
        for w in d["white_label"]:
            parts = [f"vendor: {q(w['vendor'])}", f"model: {q(w['model'])}"]
            if w.get("description"):
                parts.append(f"description: {q(w['description'])}")
            if w.get("fingerprint"):
                parts.append("fingerprint: [" + ", ".join(fingerprint(f) for f in w["fingerprint"]) + "]")
            L.append("        #{ " + ", ".join(parts) + " },")
        L.append("    ],")
    if d["ota"]:
        L.append("    ota: true,")
    dt = cfg.device_type
    if dt:
        L.append(f"    device_type: {q(dt)},")
    if d["endpoint"]:
        eps = endpoint_fn(d["endpoint"])
        L.append(f"    endpoints: #{{ {', '.join(f'{q(k) if not k.isidentifier() or k in ('default',) else k}: {v}' for k, v in eps.items())} }},")
    if meta.get("multiEndpoint"):
        L.append("    multi_endpoint: true,")
    if meta.get("multiEndpointSkip"):
        L.append(f"    multi_endpoint_skip: {json.dumps(meta['multiEndpointSkip'])},")
    if d["exposes"]:
        L += ["", "    exposes: ["] + [f"        {expose(x)}," for x in d["exposes"]] + ["    ],"]
    if fz:
        L += ["", f"    from_zigbee: [{', '.join(fz)}],"]
    if tz:
        L.append(f"    to_zigbee: [{', '.join(tz)}],")
    if exts:
        L += ["", "    extend: ["] + [f"        {x}," for x in exts] + ["    ],"]
    if cfg.lines:
        L += ["", "    configure: ["] + [f"        {x}," for x in cfg.lines] + ["    ],"]
    L.append("});")
    path = os.path.join(ROOT, "devices", "tuya", re.sub(r"[^a-z0-9]", "_", d["model"].lower()) + ".rhai")
    open(path, "w").write("\n".join(L) + "\n")
    return path


def main(argv):
    defs = {d["model"]: d for d in json.load(open(DEFS))}
    if argv and argv[0] == "--batch":
        kind = argv[1]
        dp = len(argv) > 2 and argv[2] == "dp"
        models = [m for m, x in defs.items() if x["kind"] == kind and x["dp"] == dp]
    else:
        models = argv
    ok, skipped = [], []
    for m in models:
        try:
            emit(defs[m])
            ok.append(m)
        except Unsupported as e:
            skipped.append((m, str(e)))
    print(json.dumps({"ok": ok, "skipped": skipped}))


if __name__ == "__main__":
    main(sys.argv[1:])
