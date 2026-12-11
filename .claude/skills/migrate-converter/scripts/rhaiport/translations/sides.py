"""Inline datapoint converter sides (`{from: (v, meta) => .., to: ..}`) as Rhai closures
(references/rhai-api.md, section 4: `from: |v, meta| ..` / `to: |v, meta| ..`, `()` for `undefined`).

Only pure sides belong here: a side that calls `publish`, sends other datapoints, or writes
`meta.state` / `meta.device.meta` needs a script converter (the C4 technique). Add a translation
when a batch reports `value converter function`."""

from . import HandTable

PAIRS = [
    # ZY-M100-24GV3: presence state
    (
        """(v, meta) => {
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
            }""",
    ),
    # ZY-M100-24GV3: sensitivities, 0 not published
    ("(v) => (v === 0 ? undefined : v)", "|v, meta| if v == 0 { () } else { v }"),
    # _TZE200_i48qyn9s: battery percentage from the voltage, a string from toFixed
    (
        """(value, meta) => {
        return value > 130 ? 100 : value < 70 ? 0 : ((value - 70) * 1.7).toFixed(1);
    }""",
        "|v, meta| if v > 130 { 100 } else if v < 70 { 0 } else { to_fixed((v - 70) * 1.7, 1) }",
    ),
    # TS0601_heat_meter: the fault bits by name (in the order of their bits), "OK" for none
    (
        """(value, meta) => {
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
            }""",
    ),
    # TS0601_heat_meter: the flow rate, a u32 BE / 1000 (0 for fewer bytes)
    (
        """(v) => {
        const buf = Buffer.isBuffer(v) ? v : Buffer.from(v || []);
        if (buf.length >= 4) {
            const value = buf.readUInt32BE(0);
            return value / 1000;
        }
        return 0;
    }""",
        """|v, meta| if v.len() >= 4 {
                ((v[0] << 24) | (v[1] << 16) | (v[2] << 8) | v[3]) / 1000.0
            } else { 0 }""",
    ),
    # _TZE200_i48qyn9s: fault code
    (
        """(value, meta) => {
        logger_1.logger.warning(`ERROR CODE received: ${JSON.stringify(value)}`, NS);
        return value;
    }""",
        """|v, meta| {
                log_warning(`ERROR CODE received: ${json_stringify(v)}`);
                v
            }""",
    ),
    # _TZE200_i48qyn9s: away setting
    (
        """(value) => {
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
            }""",
    ),
    # _TZE200_i48qyn9s: herdsman builds the bytes but returns nothing, so nothing is sent
    (
        """(value, meta) => {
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
        "|v, meta| ()",
    ),
    # _TZE284_z5jz7wpo: countdown in seconds, published in hours
    ("(seconds) => +(seconds / 3600).toFixed(2)", "|v, meta| js_number(to_fixed(v / 3600.0, 2))"),
    (
        "(hours) => Math.min(43200, Math.round(hours * 3600))",
        "|v, meta| { let s = math_round(v * 3600); if s > 43200 { 43200 } else { s } }",
    ),
    # _TZE284_z5jz7wpo: speed steps 0..4 as 51..255, set to the nearest step
    ("(value) => (value + 1) * 51", "|v, meta| (v + 1) * 51"),
    (
        """(value) => {
        const snappedStep = Math.max(0, Math.min(4, Math.round(value / 51) - 1));
        return tuya.enum(snappedStep);
    }""",
        """|v, meta| {
                let step = math_round(v / 51.0) - 1;
                tuya::enum_((if step > 4 { 4.0 } else if step < 0 { 0.0 } else { step }).to_int())
            }""",
    ),
    # ZY-ZHPS01-24G: presence inverted (a raw datapoint is a byte array; `===` of other types is
    # false, as Rhai's `==` across types)
    (
        """(v) => {
        if (Buffer.isBuffer(v))
            return v[0] === 0;
        return v === 0;
    }""",
        """|v, meta| if type_of(v) == "array" { v[0] == 0 } else { v == 0 }""",
    ),
    (
        "(v) => (Buffer.isBuffer(v) ? v.readUInt32BE(0) : v)",
        """|v, meta| if type_of(v) == "array" { v.read_uint32_be(0) } else { v }""",
    ),
]

SIDES = HandTable(PAIRS)
