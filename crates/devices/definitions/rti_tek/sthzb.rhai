// Rti-Tek STHZB — Temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/rti_tek.ts, "STHZB").
// The temperatures follow the unit the device shows (device meta rtiTekTemperatureUnit), its
// product name (rtiTekProductName) tells an STH2Z, which has the comfort limits on the device.
// herdsman's converters change the device meta as they convert: here a responder on the FD22
// cluster does it after them, and the converters after the unit's read the unit of the message.
// `meta.ota_battery_minimum_percentage` is left out: zigbee2mqtt doesn't read it.

const FD22 = "rtiTekFd22";
const UNIT_KEY = "rtiTekTemperatureUnit";
const PRODUCT_KEY = "rtiTekProductName";
const CONFIRMED_KEY = "rtiTekConfirmedTemperatureValues";
// [key in herdsman's humidityComfortDefaults, state key, default, STH2Z attribute]
const COMFORT = [
    ["humidityLower", "comfort_humidity_lower_limit", 30, "sth2zHumidityComfortLower"],
    ["humidityUpper", "comfort_humidity_upper_limit", 60, "sth2zHumidityComfortUpper"],
    ["temperatureLower", "comfort_temperature_lower_limit", 20, "sth2zHumidityComfortTemperatureLower"],
    ["temperatureUpper", "comfort_temperature_upper_limit", 26, "sth2zHumidityComfortTemperatureUpper"],
];
const TEMPERATURE_KINDS = [
    ["temperature", "absolute"], ["dew_point", "absolute"], ["internal_temperature_calibration", "delta"],
    ["temperature_alarm_upper", "absolute"], ["temperature_alarm_lower", "absolute"],
    ["comfort_temperature_lower_limit", "absolute"], ["comfort_temperature_upper_limit", "absolute"],
];
// [state key, attribute, scale, min, max]
const CALIBRATION = [
    ["internal_temperature_calibration", "internalTemperatureCalibration", 10, -10, 10],
    ["internal_humidity_calibration", "internalHumidityCalibration", 10, -10, 10],
    ["sample_interval", "sampleInterval", 1, 1, 3600],
];
const ALARMS = [
    ["temperature_alarm_upper", "temperatureAlarmUpper", 100, -30, 60],
    ["temperature_alarm_lower", "temperatureAlarmLower", 100, -30, 60],
    ["humidity_alarm_upper", "humidityAlarmUpper", 100, 0, 100],
    ["humidity_alarm_lower", "humidityAlarmLower", 100, 0, 100],
];
const REQUIRED_FD22 = [0x0000, 0x0002, 0xe005, 0xe006, 0xe009, 0xe00a, 0xe00b, 0xe00c, 0xe00d, 0xe00e, 0xe00f];
const STH2Z_COMFORT_FD22 = [0xe014, 0xe015, 0xe016, 0xe017];
const FAULTS = ["internal_sensor_fault", "external_sensor_fault", "low_battery", "poor_battery_status", "battery_too_low_for_ota"];
const ALARM_STATUS = ["normal", "low", "high"];

// Number(value.toFixed(precision))
fn round(value, precision) { js_number(to_fixed(value, precision)) }

fn device_meta(device) {
    let m = device.meta;
    if type_of(m) == "map" { m } else { #{} }
}

fn is_f(device) { device_meta(device)[global::UNIT_KEY] == "fahrenheit" }

fn is_sth2z(device) { device_meta(device)[global::PRODUCT_KEY] == "STH2Z" }

fn to_display(v, f) { if f { (v * 9.0) / 5.0 + 32.0 } else { v } }
fn to_celsius(v, f) { if f { ((v - 32.0) * 5.0) / 9.0 } else { v } }
fn to_display_delta(v, f) { if f { (v * 9.0) / 5.0 } else { v } }
fn to_celsius_delta(v, f) { if f { (v * 5.0) / 9.0 } else { v } }

// Number(v) of a state value that may be missing (undefined is NaN, where js_number gives 0)
fn num(v) { if v == () { js_number("x") } else { js_number(v) } }

fn is_number(v) { (type_of(v) == "i64" || type_of(v) == "f64") && js_number(v).is_finite() }

fn confirmed(device, key) {
    let values = device_meta(device)[global::CONFIRMED_KEY];
    if type_of(values) != "map" { return (); }
    let value = values[key];
    if is_number(value) { value } else { () }
}

// setConfirmedTemperatureValue for each [key, value]: one meta change with them all
fn confirm(device, pairs) {
    let values = device_meta(device)[global::CONFIRMED_KEY];
    if type_of(values) != "map" { values = #{}; }
    let changed = false;
    for p in pairs {
        if !js_number(p[1]).is_finite() { continue; }
        let previous = confirmed(device, p[0]);
        if previous != () && previous == p[1] { continue; }
        values[p[0]] = p[1];
        changed = true;
    }
    if changed { [zcl::set_device_meta(global::CONFIRMED_KEY, values)] } else { [] }
}

// resolveTemperatureWrite: whether to write, the value in °C (the state value is rounded later)
fn temperature_write(display, f, confirmed, kind) {
    let device_value = if kind == "delta" { to_celsius_delta(display, f) } else { to_celsius(display, f) };
    let write = !f || confirmed == () || (device_value - confirmed).abs() >= 0.1 - 1e-9;
    #{ write: write, value: device_value }
}

fn convert_temperature_state(state, from_f, to_f) {
    let out = #{};
    for k in global::TEMPERATURE_KINDS {
        let raw = state[k[0]];
        let value = js_number(raw);
        if raw == () || !value.is_finite() { continue; }
        if k[1] == "delta" {
            out[k[0]] = round(to_display_delta(to_celsius_delta(value, from_f), to_f), 1);
        } else {
            out[k[0]] = round(to_display(to_celsius(value, from_f), to_f), 1);
        }
    }
    out
}

fn dew_point(t, h) {
    if h <= 0 { return (); }
    let rh = math_min([math_max([h, 0.1]), 100]);
    let gamma = (rh / 100.0).ln() + (17.62 * t) / (243.12 + t);
    round((243.12 * gamma) / (17.62 - gamma), 1)
}

fn vpd(t, h) {
    let rh = math_min([math_max([h, 0]), 100]);
    let saturation = 0.6108 * ((17.27 * t) / (t + 237.3)).exp();
    round(math_max([0, saturation * (1.0 - rh / 100.0)]), 2)
}

fn state_number(state, key, fallback) {
    let v = state[key];
    if v == () { fallback } else { js_number(v) }
}

fn comfort_limit(state, i, f) {
    let c = global::COMFORT[i];
    let value = state_number(state, c[1], c[2]);
    if i >= 2 { to_celsius(value, f) } else { value }
}

fn default_comfort(state, f) {
    let out = #{};
    for c in global::COMFORT {
        if state[c[1]] != () { continue; }
        out[c[1]] = if c[0].starts_with("temperature") { round(to_display(c[2], f), 1) } else { c[2] };
    }
    out
}

// deriveEnvironment: t in °C
fn derive(t, h, state, f) {
    let out = default_comfort(state, f);
    if !js_number(t).is_finite() || !js_number(h).is_finite() { return out; }
    let dp = dew_point(t, h);
    if dp != () { out.dew_point = round(to_display(dp, f), 1); }
    out.vpd = vpd(t, h);
    out.humidity_comfort = if h < comfort_limit(state, 0, f) { "dry" } else if h > comfort_limit(state, 1, f) { "wet" }
        else if t >= comfort_limit(state, 2, f) && t <= comfort_limit(state, 3, f) { "comfort" } else { "normal" };
    out
}

fn temperature_unit(device) { if is_f(device) { "°F" } else { "°C" } }

// the unit after this message: herdsman's unit converter changes it before the later converters run
fn unit_of(msg, meta) {
    let unit = msg.data.temperatureUnit;
    if unit != () { js_number(unit) == 1 } else { is_f(meta.device) }
}

fn write_fd22(attribute, raw) { zcl::write(global::FD22, [[attribute, raw]]) }

fn comfort_index(key) {
    for i in 0..4 { if global::COMFORT[i][1] == key { return i; } }
    ()
}

fn comfort_set(key, value, meta) {
    let f = is_f(meta.device);
    let i = comfort_index(key);
    let c = global::COMFORT[i];
    let temperature = i >= 2;
    let display = js_number(value);
    let decision = if temperature { temperature_write(display, f, confirmed(meta.device, key), "absolute") } else { #{ write: true, value: display } };
    let normalized = decision.value;
    if !normalized.is_finite() || (temperature && (normalized < -20 || normalized > 60)) || (!temperature && (normalized < 0 || normalized > 100)) {
        throw `${key} is outside its supported range`;
    }
    let attribute = if is_sth2z(meta.device) { c[3] } else { () };
    let step = if temperature { 10 } else { 100 };
    let raw = if attribute != () { math_round(math_round(normalized * 100) / step) * step } else { () };
    let device_value = if raw == () { normalized } else { raw / 100.0 };
    let state_value = if temperature { round(display, 1) } else { device_value };
    let state = meta.state;
    state[key] = state_value;
    if state_number(state, global::COMFORT[0][1], 30) >= state_number(state, global::COMFORT[1][1], 60) {
        throw "comfort humidity lower limit must be below upper limit";
    }
    if comfort_limit(state, 2, f) >= comfort_limit(state, 3, f) {
        throw "comfort temperature lower limit must be below upper limit";
    }
    let actions = [];
    if attribute != () && (!temperature || decision.write) {
        actions = [write_fd22(attribute, raw)] + confirm(meta.device, [[key, device_value]]);
    }
    let out = #{};
    out[key] = state_value;
    out += derive(to_celsius(num(state.temperature), f), num(state.humidity), state, f);
    #{ actions: actions, state: out }
}

fn comfort_get(key, meta) {
    let i = comfort_index(key);
    if is_sth2z(meta.device) { [zcl::read(global::FD22, [global::COMFORT[i][3]])] } else { [] }
}

fn setting_set(key, value, meta, setting, temperature, kind, validate) {
    let f = is_f(meta.device);
    let display = js_number(value);
    let decision = if temperature { temperature_write(display, f, confirmed(meta.device, key), kind) } else { #{ write: true, value: display } };
    let normalized = decision.value;
    if !normalized.is_finite() || normalized < setting[3] || normalized > setting[4] {
        throw `${key} is outside its supported range`;
    }
    if validate { validate_alarms(key, normalized, meta, f); }
    let raw = math_round(normalized * setting[2]);
    let actions = [];
    if !temperature || decision.write {
        actions.push(write_fd22(setting[1], raw));
        if temperature { actions += confirm(meta.device, [[key, raw / js_number(setting[2])]]); }
    }
    let state = #{};
    state[key] = if temperature { round(display, 1) } else { raw / js_number(setting[2]) };
    #{ actions: actions, state: state }
}

// validateAlarmLimits over the state in °C with the new value
fn validate_alarms(key, normalized, meta, f) {
    let s = #{};
    for a in global::ALARMS {
        let v = meta.state[a[0]];
        if v == () { continue; }
        s[a[0]] = if a[0].starts_with("temperature") { to_celsius(js_number(v), f) } else { js_number(v) };
    }
    s[key] = normalized;
    if s.temperature_alarm_lower != () && s.temperature_alarm_upper != () && s.temperature_alarm_upper - s.temperature_alarm_lower < 0.2 - 1e-9 {
        throw "temperature alarm upper must be at least 0.2 C above lower";
    }
    if s.humidity_alarm_lower != () && s.humidity_alarm_upper != () && s.humidity_alarm_upper - s.humidity_alarm_lower < 2 {
        throw "humidity alarm upper must be at least 2 %RH above lower";
    }
}

fn setting_of(table, key) {
    for s in table { if s[0] == key { return s; } }
    ()
}

fn normalize_product_name(value) {
    let s = if value == () { "" } else { value.to_string() };
    s.trim();
    s.make_upper();
    s
}

fn format_fault_code(value) {
    let raw = js_int(value) & 0xffffffff;
    if raw == 0 { return "none"; }
    let faults = [];
    for bit in 0..5 { if (raw & (1 << bit)) != 0 { faults.push(global::FAULTS[bit]); } }
    let unknown = raw & 0xffffffe0;
    if unknown != 0 {
        let hex = js_string(unknown, 16);
        while hex.len() < 8 { hex = "0" + hex; }
        faults.push(`unknown_0x${hex}`);
    }
    join(faults, ",")
}

fn alarm_status(value) {
    let n = js_number(value);
    for i in 0..3 { if i == n { return global::ALARM_STATUS[i]; } }
    `unknown_${js_string(n)}`
}

// The meta herdsman's FD22 converters change as they convert, in their order
fn fd22_meta(msg, meta) {
    let device = meta.device;
    let data = msg.data;
    let pairs = [];
    let actions = [];
    if is_sth2z(device) {
        for i in 2..4 {
            let raw = data[global::COMFORT[i][3]];
            if raw != () { pairs.push([global::COMFORT[i][1], js_number(raw) / 100.0]); }
        }
    }
    if data.productName != () {
        let name = normalize_product_name(data.productName);
        actions.push(zcl::set_device_meta(global::PRODUCT_KEY, name));
        if device_meta(device)[global::PRODUCT_KEY] != name { actions.push(zcl::exposes_changed()); }
    }
    if data.temperatureUnit != () {
        let f = js_number(data.temperatureUnit) == 1;
        actions.push(zcl::set_device_meta(global::UNIT_KEY, if f { "fahrenheit" } else { "celsius" }));
        if is_f(device) != f { actions.push(zcl::exposes_changed()); }
    }
    let raw = data.internalTemperatureCalibration;
    if raw != () { pairs.push(["internal_temperature_calibration", js_number(raw) / 10.0]); }
    for a in [global::ALARMS[0], global::ALARMS[1]] {
        let raw = data[a[1]];
        if raw != () { pairs.push([a[0], js_number(raw) / 100.0]); }
    }
    actions + confirm(device, pairs)
}

// readFd22Attributes: batches of four, a failed batch read one by one, three rounds 1 s apart
fn fd22_round(ieee, remaining, attempt, rest) {
    let batches = [];
    let i = 0;
    while i < remaining.len() { batches.push(remaining.extract(i, 4)); i += 4; }
    fd22_batches(ieee, batches, 0, [], attempt, rest)
}

fn fd22_batches(ieee, batches, i, failed, attempt, rest) {
    if i >= batches.len() {
        if failed.is_empty() { return rest; }
        if attempt < 2 { return [zcl::wait(1000)] + fd22_round(ieee, failed, attempt + 1, rest); }
        let ids = failed.map(|id| "0x" + js_string(id, 16));
        return [zcl::fail(`STHZB '${ieee}' did not return required FD22 attributes: ${join(ids, ", ")}`)];
    }
    let batch = batches[i];
    [zcl::read_then(zcl::read("64802", batch), |values, meta| {
        if meta.error == () { return #{ actions: fd22_batches(ieee, batches, i + 1, failed, attempt, rest) }; }
        if batch.len() == 1 { return #{ actions: fd22_batches(ieee, batches, i + 1, failed + batch, attempt, rest) }; }
        let split = batches.extract(0, i) + batch.map(|id| [id]) + batches.extract(i + 1);
        #{ actions: fd22_batches(ieee, split, i, failed, attempt, rest) }
    }, #{ on_failure: "continue" })]
}

// readProductName: three attempts 1 s apart, then the FD22 attributes (an STH2Z's comfort ones too)
fn product_name(ieee, attempt) {
    [zcl::read_then(zcl::read(global::FD22, ["productName"]), |values, meta| {
        let error = if meta.error != () { "Error: " + meta.error } else {
            let name = normalize_product_name(values.productName);
            if name != "" {
                let comfort = if name == "STH2Z" { fd22_round(ieee, global::STH2Z_COMFORT_FD22, 0, []) } else { [] };
                return #{ actions: [zcl::set_device_meta(global::PRODUCT_KEY, name)] + fd22_round(ieee, global::REQUIRED_FD22, 0, comfort) };
            }
            "Error: empty productName response"
        };
        if attempt < 2 { return #{ actions: [zcl::wait(1000)] + product_name(ieee, attempt + 1) }; }
        #{ actions: [zcl::fail(`STHZB '${ieee}' did not return required FD22 productName after 3 attempts: ${error}`)] }
    }, #{ on_failure: "continue" })]
}

fn reporting_configuration(ieee, cluster, attribute) {
    zcl::attempt([zcl::read_reporting_config(cluster, [attribute], #{ endpoint: 1 })],
        [zcl::warn(`STHZB '${ieee}' failed to read ${cluster}.${attribute} reporting configuration: {error}`)])
}

device(#{
    zigbee_model: ["STHZB"],
    model: "STHZB",
    vendor: "Rti-Tek",
    description: "Temperature and humidity sensor",
    ota: true,

    extend: [
        custom_cluster("rtiTekFd22", 64802, #{ "temperatureUnit": #{ id: 0, type: 48, write: true, max: 255 }, "faultCode": #{ id: 2, type: 35, max: 4294967295 }, "productName": #{ id: 3, type: 66 }, "internalTemperatureCalibration": #{ id: 57349, type: 40, write: true, min: -128 }, "internalHumidityCalibration": #{ id: 57350, type: 40, write: true, min: -128 }, "sampleInterval": #{ id: 57353, type: 33, write: true, max: 65535 }, "temperatureAlarmUpper": #{ id: 57354, type: 41, write: true, min: -32768 }, "temperatureAlarmLower": #{ id: 57355, type: 41, write: true, min: -32768 }, "humidityAlarmUpper": #{ id: 57356, type: 33, write: true, max: 65535 }, "humidityAlarmLower": #{ id: 57357, type: 33, write: true, max: 65535 }, "temperatureAlarmStatus": #{ id: 57358, type: 48, max: 255 }, "humidityAlarmStatus": #{ id: 57359, type: 48, max: 255 }, "sth2zHumidityComfortLower": #{ id: 57364, type: 33, write: true, max: 65535 }, "sth2zHumidityComfortUpper": #{ id: 57365, type: 33, write: true, max: 65535 }, "sth2zHumidityComfortTemperatureLower": #{ id: 57366, type: 41, write: true, min: -32768 }, "sth2zHumidityComfortTemperatureUpper": #{ id: 57367, type: 41, write: true, min: -32768 } }),
        // sth1zTemperature
        extend(#{
            exposes: |device, options| [e::numeric("temperature", access::STATE).with_unit(temperature_unit(device)).with_value_step(0.1)],
            from_zigbee: [#{ cluster: "msTemperatureMeasurement", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
                if msg.data.measuredValue == () { return; }
                #{ temperature: round(to_display(js_number(msg.data.measuredValue) / 100.0, is_f(meta.device)), 1) }
            } }],
        }),
        humidity(#{ reporting: false }),
        battery(#{ percentage_reporting: false }),
        // sth1zDerivedEnvironment
        extend(#{
            exposes: |device, options| {
                let f = is_f(device);
                let unit = temperature_unit(device);
                [
                    e::numeric("dew_point", access::STATE).with_unit(unit).with_value_step(0.1).with_homeassistant(#{ name: "Dew point" }),
                    e::numeric("vpd", access::STATE).with_unit("kPa").with_value_step(0.01),
                    e::enum_("humidity_comfort", access::STATE, ["dry", "comfort", "wet", "normal"]),
                    e::numeric("comfort_humidity_lower_limit", access::STATE_SET).with_category("config").with_unit("%").with_value_min(0).with_value_max(100).with_value_step(1),
                    e::numeric("comfort_humidity_upper_limit", access::STATE_SET).with_category("config").with_unit("%").with_value_min(0).with_value_max(100).with_value_step(1),
                    e::numeric("comfort_temperature_lower_limit", access::STATE_SET).with_category("config").with_unit(unit).with_value_min(if f { -4 } else { -20 }).with_value_max(if f { 140 } else { 60 }).with_value_step(if f { 0.2 } else { 0.1 }),
                    e::numeric("comfort_temperature_upper_limit", access::STATE_SET).with_category("config").with_unit(unit).with_value_min(if f { -4 } else { -20 }).with_value_max(if f { 140 } else { 60 }).with_value_step(if f { 0.2 } else { 0.1 }),
                ]
            },
            from_zigbee: [
                #{ cluster: "msTemperatureMeasurement", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
                    if msg.data.measuredValue == () { return; }
                    derive(js_number(msg.data.measuredValue) / 100.0, num(meta.state.humidity), meta.state, is_f(meta.device))
                } },
                #{ cluster: "msRelativeHumidity", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
                    if msg.data.measuredValue == () { return; }
                    let f = is_f(meta.device);
                    derive(to_celsius(num(meta.state.temperature), f), js_number(msg.data.measuredValue) / 100.0, meta.state, f)
                } },
            ],
            to_zigbee: [#{ key: ["comfort_humidity_lower_limit", "comfort_humidity_upper_limit", "comfort_temperature_lower_limit", "comfort_temperature_upper_limit"],
                convert_set: |key, value, meta| comfort_set(key, value, meta),
                convert_get: |key, meta| comfort_get(key, meta) }],
        }),
        // sth2zComfortSettings
        extend(#{
            from_zigbee: [#{ cluster: "rtiTekFd22", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
                if !is_sth2z(meta.device) { return; }
                let f = is_f(meta.device);
                let result = #{};
                for i in 0..4 {
                    let c = global::COMFORT[i];
                    let raw = msg.data[c[3]];
                    if raw == () { continue; }
                    let value = js_number(raw) / 100.0;
                    result[c[1]] = if i >= 2 { round(to_display(value, f), 1) } else { round(value, 0) };
                }
                if result.is_empty() { return; }
                let state = meta.state + result;
                result + derive(to_celsius(num(state.temperature), f), num(state.humidity), state, f)
            } }],
            // what herdsman's FD22 converters keep in the device meta
            responders: [#{ cluster: "rtiTekFd22", types: ["attributeReport", "readResponse"], respond: |msg, meta| fd22_meta(msg, meta) }],
        }),
        // sthzbProductName
        extend(#{
            exposes: [e::text("product_name", access::STATE_GET).with_category("diagnostic")],
            from_zigbee: [#{ cluster: "rtiTekFd22", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
                if msg.data.productName == () { return; }
                #{ product_name: normalize_product_name(msg.data.productName) }
            } }],
            to_zigbee: [#{ key: ["product_name"], convert_get: |key, meta| [zcl::read(global::FD22, ["productName"])] }],
        }),
        // sth1zTemperatureUnit
        extend(#{
            exposes: [e::enum_("temperature_unit", access::STATE_SET, ["celsius", "fahrenheit"]).with_category("config")],
            from_zigbee: [#{ cluster: "rtiTekFd22", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
                if msg.data.temperatureUnit == () { return; }
                let f = js_number(msg.data.temperatureUnit) == 1;
                #{ temperature_unit: if f { "fahrenheit" } else { "celsius" } } + convert_temperature_state(meta.state, is_f(meta.device), f)
            } }],
            to_zigbee: [#{ key: ["temperature_unit"],
                convert_set: |key, value, meta| {
                    if value != "celsius" && value != "fahrenheit" { throw "temperature_unit must be celsius or fahrenheit"; }
                    let f = value == "fahrenheit";
                    let previous = is_f(meta.device);
                    let actions = [write_fd22("temperatureUnit", if f { 1 } else { 0 }), zcl::set_device_meta(global::UNIT_KEY, value)];
                    if previous != f { actions.push(zcl::exposes_changed()); }
                    #{ actions: actions, state: #{ temperature_unit: value } + convert_temperature_state(meta.state, previous, f) }
                },
                convert_get: |key, meta| [zcl::read(global::FD22, ["temperatureUnit"])] }],
        }),
        // sth1zCalibrationSettings
        extend(#{
            exposes: |device, options| {
                let f = is_f(device);
                [
                    e::numeric("internal_temperature_calibration", access::STATE_SET).with_category("config").with_unit(temperature_unit(device)).with_value_min(if f { -18 } else { -10 }).with_value_max(if f { 18 } else { 10 }).with_value_step(0.1),
                    e::numeric("internal_humidity_calibration", access::STATE_SET).with_category("config").with_unit("%").with_value_min(-10).with_value_max(10).with_value_step(0.1),
                    e::numeric("sample_interval", access::STATE_SET).with_category("config").with_unit("s").with_value_min(1).with_value_max(3600).with_value_step(1),
                ]
            },
            from_zigbee: [#{ cluster: "rtiTekFd22", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
                let result = #{};
                for s in global::CALIBRATION {
                    let raw = msg.data[s[1]];
                    if raw == () { continue; }
                    let value = js_number(raw) / js_number(s[2]);
                    result[s[0]] = if s[0] == "internal_temperature_calibration" { round(to_display_delta(value, unit_of(msg, meta)), 1) } else { value };
                }
                if result.is_empty() { () } else { result }
            } }],
            to_zigbee: [#{ key: ["internal_temperature_calibration", "internal_humidity_calibration", "sample_interval"],
                convert_set: |key, value, meta| setting_set(key, value, meta, setting_of(global::CALIBRATION, key), key == "internal_temperature_calibration", "delta", false),
                convert_get: |key, meta| [zcl::read(global::FD22, [setting_of(global::CALIBRATION, key)[1]])] }],
        }),
        // sth1zAlarmSettings
        extend(#{
            exposes: |device, options| {
                let f = is_f(device);
                let unit = temperature_unit(device);
                [
                    e::numeric("temperature_alarm_upper", access::STATE_SET).with_category("config").with_unit(unit).with_value_min(if f { -22 } else { -30 }).with_value_max(if f { 140 } else { 60 }).with_value_step(0.1),
                    e::numeric("temperature_alarm_lower", access::STATE_SET).with_category("config").with_unit(unit).with_value_min(if f { -22 } else { -30 }).with_value_max(if f { 140 } else { 60 }).with_value_step(0.1),
                    e::numeric("humidity_alarm_upper", access::STATE_SET).with_category("config").with_unit("%").with_value_min(0).with_value_max(100).with_value_step(1),
                    e::numeric("humidity_alarm_lower", access::STATE_SET).with_category("config").with_unit("%").with_value_min(0).with_value_max(100).with_value_step(1),
                ]
            },
            from_zigbee: [#{ cluster: "rtiTekFd22", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
                let result = #{};
                for a in global::ALARMS {
                    let raw = msg.data[a[1]];
                    if raw == () { continue; }
                    let value = js_number(raw) / 100.0;
                    result[a[0]] = if a[0].starts_with("temperature") { round(to_display(value, unit_of(msg, meta)), 1) } else { value };
                }
                if result.is_empty() { () } else { result }
            } }],
            to_zigbee: [#{ key: ["temperature_alarm_upper", "temperature_alarm_lower", "humidity_alarm_upper", "humidity_alarm_lower"],
                convert_set: |key, value, meta| setting_set(key, value, meta, setting_of(global::ALARMS, key), key.starts_with("temperature"), "absolute", true),
                convert_get: |key, meta| [zcl::read(global::FD22, [setting_of(global::ALARMS, key)[1]])] }],
        }),
        // sth1zDiagnostics
        extend(#{
            exposes: [
                e::text("fault_status", access::STATE_GET).with_category("diagnostic"),
                e::enum_("temperature_alarm_status", access::STATE_GET, ["normal", "low", "high"]).with_category("diagnostic"),
                e::enum_("humidity_alarm_status", access::STATE_GET, ["normal", "low", "high"]).with_category("diagnostic"),
            ],
            from_zigbee: [#{ cluster: "rtiTekFd22", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
                let result = #{};
                if msg.data.faultCode != () { result.fault_status = format_fault_code(js_number(msg.data.faultCode)); }
                if msg.data.temperatureAlarmStatus != () { result.temperature_alarm_status = alarm_status(msg.data.temperatureAlarmStatus); }
                if msg.data.humidityAlarmStatus != () { result.humidity_alarm_status = alarm_status(msg.data.humidityAlarmStatus); }
                if result.is_empty() { () } else { result }
            } }],
            to_zigbee: [
                #{ key: ["fault_status"], convert_get: |key, meta| [zcl::read(global::FD22, ["faultCode"])] },
                #{ key: ["temperature_alarm_status"], convert_get: |key, meta| [zcl::read(global::FD22, ["temperatureAlarmStatus"])] },
                #{ key: ["humidity_alarm_status"], convert_get: |key, meta| [zcl::read(global::FD22, ["humidityAlarmStatus"])] },
            ],
        }),
    ],

    configure: [zcl::computed(|meta| {
        let ieee = meta.device.ieee_address;
        let endpoint = meta.device.get_endpoint(1);
        if endpoint == () { return [zcl::fail(`STHZB '${ieee}' has no endpoint 1`)]; }
        let steps = [];
        if 0x0020 in endpoint.input_clusters {
            // herdsman also lets an error naming UNSUPPORTED_COMMAND pass, a status its table doesn't have (0x81 is UNSUP_COMMAND)
            steps.push(zcl::ignore_status([zcl::write("genPollCtrl", [["fastPollTimeout", 120]], #{ endpoint: 1 })], ["UNSUPPORTED_ATTRIBUTE"]));
        }
        steps += [
            zcl::read("msTemperatureMeasurement", ["measuredValue"], #{ endpoint: 1 }),
            zcl::read("msRelativeHumidity", ["measuredValue"], #{ endpoint: 1 }),
            zcl::read("genPowerCfg", ["batteryVoltage", "batteryPercentageRemaining"], #{ endpoint: 1 }),
            reporting_configuration(ieee, "msTemperatureMeasurement", "measuredValue"),
            reporting_configuration(ieee, "msRelativeHumidity", "measuredValue"),
            reporting_configuration(ieee, "genPowerCfg", "batteryPercentageRemaining"),
            zcl::wait(3000),
        ];
        steps + product_name(ieee, 0)
    })],
});
