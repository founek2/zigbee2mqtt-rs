"""Hand translations of inline datapoint converter sides (`{from: (v, meta) => .., to: ..}`) to Rhai
closures. The key is the JavaScript of one side as herdsman-converters' dist has it, compared by
`normalize` (comments dropped, whitespace collapsed); the value is the Rhai side (references/
rhai-api.md, section 4: `from: |v, meta| ..` / `to: |v, meta| ..`, `()` for `undefined`).

Only pure sides belong here: a side that calls `publish`, sends other datapoints, or writes
`meta.state` / `meta.device.meta` needs a script converter (the C4 technique). Add a translation
when a batch reports `value converter function`, then rerun the batch.
"""
import re


def normalize(src):
    src = re.sub(r"//[^\n]*", "", src)
    return re.sub(r"\s+", " ", src).strip()


_SIDES = [
    # ZY-M100-24GV3: presence state
    ("""(v, meta) => {
        if (v === 0) { return { state: "none", presence: false, }; }
        if (v === 1) { return { state: "presence", presence: true, }; }
        if (v === 2) { return { state: "move", presence: true, }; }
        return { state: "none", presence: false, };
    }""",
     """|v, meta| if v == 1 {
                #{ state: "presence", presence: true }
            } else if v == 2 {
                #{ state: "move", presence: true }
            } else {
                #{ state: "none", presence: false }
            }"""),
    # ZY-M100-24GV3: sensitivities, 0 not published
    ("(v) => (v === 0 ? undefined : v)", "|v, meta| if v == 0 { () } else { v }"),
    # _TZE200_i48qyn9s: battery percentage from the voltage, a string from toFixed
    ("""(value, meta) => {
        return value > 130 ? 100 : value < 70 ? 0 : ((value - 70) * 1.7).toFixed(1);
    }""",
     "|v, meta| if v > 130 { 100 } else if v < 70 { 0 } else { to_fixed((v - 70) * 1.7, 1) }"),
    # TS0601_heat_meter: the fault bits by name (in the order of their bits), "OK" for none
    ("""(value, meta) => {
        const faults = [];
        const faultMap = {
            1: "battery_alarm",
            2: "magnetism_alarm",
            4: "cover_alarm",
            8: "credit_alarm",
            16: "switch_gaps_alarm",
            32: "meter_body_alarm",
            64: "abnormal_water_alarm",
            128: "arrearage_alarm",
            256: "overflow_alarm",
            512: "revflow_alarm",
            1024: "over_pre_alarm",
            2048: "empty_pip_alarm",
            4096: "transduce_alarm",
        };
        if (value === 0) {
            return "OK";
        }
        for (const [bit, name] of Object.entries(faultMap)) {
            if (value & Number.parseInt(bit, 10)) {
                faults.push(name);
            }
        }
        return faults.join(", ");
    }""",
     """|v, meta| if v == 0 { "OK" } else {
                let names = ["battery_alarm", "magnetism_alarm", "cover_alarm", "credit_alarm",
                    "switch_gaps_alarm", "meter_body_alarm", "abnormal_water_alarm", "arrearage_alarm",
                    "overflow_alarm", "revflow_alarm", "over_pre_alarm", "empty_pip_alarm", "transduce_alarm"];
                let faults = "";
                for i in 0..13 {
                    if (v & (1 << i)) != 0 {
                        if faults != "" { faults += ", "; }
                        faults += names[i];
                    }
                }
                faults
            }"""),
    # TS0601_heat_meter: the flow rate, a u32 BE / 1000 (0 for fewer bytes)
    ("""(v) => {
        const buf = Buffer.isBuffer(v) ? v : Buffer.from(v || []);
        if (buf.length >= 4) {
            const value = buf.readUInt32BE(0);
            return value / 1000;
        }
        return 0;
    }""",
     """|v, meta| if v.len() >= 4 {
                ((v[0] << 24) | (v[1] << 16) | (v[2] << 8) | v[3]) / 1000.0
            } else { 0 }"""),
    # _TZE200_i48qyn9s: fault code
    ("""(value, meta) => {
        logger_1.logger.warning(`ERROR CODE received: ${JSON.stringify(value)}`, NS);
        return value;
    }""",
     """|v, meta| {
                log_warning(`ERROR CODE received: ${json_stringify(v)}`);
                v
            }"""),
    # _TZE200_i48qyn9s: away setting
    ("""(value) => {
        return {
            year: value[0] + 2000,
            month: value[1],
            day: value[2],
            hour: value[3],
            minute: value[4],
            away_preset_temperature: Number((value[5] / 2).toFixed(1)),
            away_preset_days: (value[6] << 8) | value[7],
        };
    }""",
     """|v, meta| #{
                year: v[0] + 2000,
                month: v[1],
                day: v[2],
                hour: v[3],
                minute: v[4],
                away_preset_temperature: js_number(to_fixed(v[5] / 2.0, 1)),
                away_preset_days: (v[6] << 8) | v[7],
            }"""),
    # _TZE200_i48qyn9s: herdsman builds the bytes but returns nothing, so nothing is sent
    ("""(value, meta) => {
        const output = new Uint8Array(8);
        output[0] = value.year > 2000 ? value.year - 2000 : value.year;
        output[1] = value.month;
        output[2] = value.day;
        output[3] = value.hour;
        output[4] = value.minute;
        output[5] = Math.round(value.awayPresetTemperature * 2);
        output[7] = value.awayPresetDays & 0xff;
        output[6] = value.awayPresetDays >> 8;
        logger_1.logger.debug(JSON.stringify({ "send to tuya": output, "value was": value }), NS);
    }""",
     "|v, meta| ()"),
    # _TZE284_z5jz7wpo: countdown in seconds, published in hours
    ("(seconds) => +(seconds / 3600).toFixed(2)", "|v, meta| js_number(to_fixed(v / 3600.0, 2))"),
    ("(hours) => Math.min(43200, Math.round(hours * 3600))",
     "|v, meta| { let s = math_round(v * 3600); if s > 43200 { 43200 } else { s } }"),
    # _TZE284_z5jz7wpo: speed steps 0..4 as 51..255, set to the nearest step
    ("(value) => (value + 1) * 51", "|v, meta| (v + 1) * 51"),
    ("""(value) => {
        const snappedStep = Math.max(0, Math.min(4, Math.round(value / 51) - 1));
        return tuya.enum(snappedStep);
    }""",
     """|v, meta| {
                let step = math_round(v / 51.0) - 1;
                tuya::enum_((if step > 4 { 4.0 } else if step < 0 { 0.0 } else { step }).to_int())
            }"""),
    # ZY-ZHPS01-24G: presence inverted (a raw datapoint is a byte array; `===` of other types is
    # false, as Rhai's `==` across types)
    ("""(v) => {
        if (Buffer.isBuffer(v))
            return v[0] === 0;
        return v === 0;
    }""",
     """|v, meta| if type_of(v) == "array" { v[0] == 0 } else { v == 0 }"""),
    ("(v) => (Buffer.isBuffer(v) ? v.readUInt32BE(0) : v)",
     """|v, meta| if type_of(v) == "array" { v.read_uint32_be(0) } else { v }"""),
]

SIDES = {normalize(js): rhai for js, rhai in _SIDES}


def side(src):
    """The Rhai translation of one inline side, or None."""
    return SIDES.get(normalize(src))


# `fzConvert` functions of `m.numeric` / `m.enumLookup` & co, which replace the extend's converter:
# the `convert` closure of a script converter (`|msg, meta| ..`, `()` publishes nothing).
_FZ_CONVERTS = [
    # ZG-303Z-z (pvvx/ZigbeeTLc): air humidity on endpoint 1, soil moisture on endpoint 2
    ("""(_model, msg) => {
        if (msg.endpoint.ID !== 1 || msg.data.measuredValue === undefined)
            return;
        return { humidity: msg.data.measuredValue / 100 };
    }""",
     """|msg, meta| {
                if msg.endpoint != 1 || !("measuredValue" in msg.data) {
                    return ();
                }
                #{ humidity: msg.data.measuredValue / 100.0 }
            }"""),
    ("""(_model, msg) => {
        if (msg.endpoint.ID !== 2 || msg.data.measuredValue === undefined)
            return;
        return { soil_moisture: msg.data.measuredValue / 100 };
    }""",
     """|msg, meta| {
                if msg.endpoint != 2 || !("measuredValue" in msg.data) {
                    return ();
                }
                #{ soil_moisture: msg.data.measuredValue / 100.0 }
            }"""),
    # namron.ts 4512785: temperatures, an invalid reading (0x8000) publishes nothing
    ("""(model, msg) => {
                    if (msg.data.currentTemperature !== undefined) {
                        const raw = msg.data.currentTemperature;
                        if (raw !== -32768 && raw !== 0x8000) {
                            return { device_temperature: utils.precisionRound(raw, 2) / 10 };
                        }
                    }
                }""",
     """|msg, meta| {
                if "currentTemperature" in msg.data {
                    let raw = msg.data.currentTemperature;
                    if raw != -32768 && raw != 0x8000 {
                        return #{ device_temperature: precision_round(raw, 2) / 10.0 };
                    }
                }
                ()
            }"""),
    ("""(model, msg) => {
                    if (msg.data.measuredValue !== undefined) {
                        const raw = msg.data.measuredValue;
                        if (raw !== -32768 && raw !== 0x8000) {
                            return { ntc1_temperature: utils.precisionRound(raw, 2) / 100 };
                        }
                    }
                }""",
     """|msg, meta| {
                if "measuredValue" in msg.data {
                    let raw = msg.data.measuredValue;
                    if raw != -32768 && raw != 0x8000 {
                        return #{ ntc1_temperature: precision_round(raw, 2) / 100.0 };
                    }
                }
                ()
            }"""),
    ("""(model, msg) => {
                    if (msg.data.ntc2Temperature !== undefined) {
                        const raw = msg.data.ntc2Temperature;
                        if (raw !== -32768 && raw !== 0x8000) {
                            return { ntc2_temperature: utils.precisionRound(raw, 2) / 100 };
                        }
                    }
                }""",
     """|msg, meta| {
                if "ntc2Temperature" in msg.data {
                    let raw = msg.data.ntc2Temperature;
                    if raw != -32768 && raw != 0x8000 {
                        return #{ ntc2_temperature: precision_round(raw, 2) / 100.0 };
                    }
                }
                ()
            }"""),
    # lib/ikea.ts ikeaMotionSensorTriggerMode: published for any report of the cluster
    ("""fzConvert(model, msg, publish, options, meta) {
        return { lux_value: msg.data.onOnlyWhenDark ? "only_when_dark" : "always" };
    }""",
     """|msg, meta| #{ lux_value: if js_truthy(msg.data.onOnlyWhenDark) { "only_when_dark" } else { "always" } }"""),
]

FZ_CONVERTS = {normalize(js): rhai for js, rhai in _FZ_CONVERTS}


# `validate` functions of `m.text`, which throw when a value can't be written: a closure
# `|value, meta| ..` (Rhai's `len()` counts characters, JavaScript's `length` UTF-16 units).
_VALIDATES = [
    # elko.ts 4523430 display_text
    ("""(value) => {
                    (0, utils_1.assertString)(value);
                    if (value.length > 14)
                        throw new Error("Length of text is greater than 14");
                }""",
     """|value, meta| {
                assert_string(value);
                if value.len() > 14 {
                    throw "Length of text is greater than 14";
                }
            }"""),
]

VALIDATES = {normalize(js): rhai for js, rhai in _VALIDATES}


def validate(src):
    """The Rhai closure of a `validate` function, or None."""
    return VALIDATES.get(normalize(src))


def fz_convert(src):
    """The Rhai `convert` closure of an `fzConvert` function, or None."""
    return FZ_CONVERTS.get(normalize(src))


# `scale` functions of read-only numerics (`scale(value, "from")`): a closure `|v, meta| ..`.
_SCALES = [
    # develco.voc(): ppb to µg/m³ (`ppbToUgM3 = 4.5`)
    ("""(value, type) => {
        if (type === "from") {
            return value * ppbToUgM3;
        }
        return value;
    }""",
     "|v, meta| v * 4.5"),
    # Candeo C-ZB-SEMO luxScale
    ("""(value, type) => {
        let result = value;
        if (type === "from") {
            result = 10 ** ((result - 1) / 10000);
            if (result > 0 && result <= 2200) {
                result = -7.969192 + 0.0151988 * result;
            }
            else if (result > 2200 && result <= 2500) {
                result = -1069.189434 + 0.4950663 * result;
            }
            else if (result > 2500) {
                result = 78029.21628 - 61.73575 * result + 0.01223567 * result ** 2;
            }
            result = Math.max(result, 1);
        }
        return result;
    }""",
     """|v, meta| {
            let result = 10.0 ** ((v - 1) / 10000.0);
            if result > 0.0 && result <= 2200.0 {
                result = -7.969192 + 0.0151988 * result;
            } else if result > 2200.0 && result <= 2500.0 {
                result = -1069.189434 + 0.4950663 * result;
            } else if result > 2500.0 {
                result = 78029.21628 - 61.73575 * result + 0.01223567 * result ** 2;
            }
            max(result, 1.0)
        }"""),
]

SCALES = {normalize(js): rhai for js, rhai in _SCALES}


def scale(src):
    """The Rhai closure of a numeric `scale` function, or None."""
    return SCALES.get(normalize(src))


# `endpoint` functions computing the endpoint names from the device's endpoints: a closure
# `|device| #{ name: id }` (`device.endpoints`, `device.get_endpoint(id)`; rhai-api.md).
_ENDPOINTS = [
    # seastar_intelligence.ts 020B0B (herdsman-converters issue 5463)
    ("(device) => { const endpoint = device.endpoints.find((e) => e.inputClusters.includes(6))?.ID ?? 1; return { default: endpoint }; }",
     """|device| {
        // the first endpoint with genOnOff (https://github.com/Koenkk/zigbee-herdsman-converters/issues/5463)
        let on_off = device.endpoints.filter(|e| 6 in e.input_clusters);
        #{ "default": if on_off.is_empty() { 1 } else { on_off[0].id } }
    }"""),
    # gledopto.ts GL-C-007-2ID
    ("(device) => { if (device.getEndpoint(10) && device.getEndpoint(11) && device.getEndpoint(13)) { return { rgb: 11, white: 10 }; } if (device.getEndpoint(11) && device.getEndpoint(12) && device.getEndpoint(13)) { return { rgb: 11, white: 12 }; } return { rgb: 11, white: 15 }; }",
     """|device| {
        if device.get_endpoint(10) != () && device.get_endpoint(11) != () && device.get_endpoint(13) != () {
            return #{ rgb: 11, white: 10 };
        }
        if device.get_endpoint(11) != () && device.get_endpoint(12) != () && device.get_endpoint(13) != () {
            return #{ rgb: 11, white: 12 };
        }
        #{ rgb: 11, white: 15 }
    }"""),
    # gledopto.ts GL-S-003Z (zigbee2mqtt issues 5169, 5681)
    ("(device) => { if (device.getEndpoint(12)) return { default: 12 }; return { default: 11 }; }",
     "|device| #{ \"default\": if device.get_endpoint(12) != () { 12 } else { 11 } }"),
    # moes.ts ZK-EU-2U
    ("(device) => { const hasEndpoint2 = !!device.getEndpoint(2); return { l1: 1, l2: hasEndpoint2 ? 2 : 7 }; }",
     "|device| #{ l1: 1, l2: if device.get_endpoint(2) != () { 2 } else { 7 } }"),
]

ENDPOINTS = {normalize(js): rhai for js, rhai in _ENDPOINTS}


def endpoints(src):
    """The Rhai closure of an `endpoint` function reading the device, or None."""
    return ENDPOINTS.get(normalize(src))
