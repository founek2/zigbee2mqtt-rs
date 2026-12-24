// Develco ZHEMI101 — Energy/gas/water meter interface
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "ZHEMI101").

// The meter configuration herdsman keeps per endpoint (`zhemi101MeterConfigCache`, in memory)
// is in the device's store under `zhemi101_<endpoint>`: the interface mode and the standard
// metering attributes last seen, which say how the readings are scaled.
import "local";

const UINT48_MAX = 281474976710655;
// zhemi101UnitInfo by unitOfMeasure: [kind, factor to kWh or m³]
const UNIT_INFO = [[0, "energy", 1.0], [1, "volume", 1.0], [2, "volume", 0.028316846592], [3, "volume", 2.8316846592],
    [4, "volume", 0.003785411784], [5, "volume", 0.00454609], [6, "energy", 0.00029307107017222], [7, "volume", 0.001]];
// constants.develcoInterfaceMode
const INTERFACE_MODES = [["0", "electricity"], ["1", "gas"], ["2", "water"], ["256", "kamstrup-kmp"], ["257", "linky"],
    ["258", "IEC62056-21"], ["259", "DSMR-2.3"], ["260", "DSMR-4.0"]];
const METERING_CONFIGURATION = ["unitOfMeasure", "multiplier", "divisor", "summaFormatting", "demandFormatting", "meteringDeviceType"];

fn cache_key(endpoint) { `zhemi101_${endpoint}` }

// The endpoint a `/set` goes to: the topic's, else `default` (2)
fn set_endpoint(meta) { meta.endpoints[meta.endpoint_name ?? "default"] ?? 1 }

// zhemi101ToNumber: a finite number, a numeric string, else ()
fn to_num(value) {
    let t = type_of(value);
    if t == "i64" { return value; }
    if t == "f64" { return if value.is_finite() { value } else { () }; }
    if t == "string" && trim_copy(value) != "" {
        let n = js_number(value);
        if type_of(n) == "f64" && !n.is_finite() { return (); }
        return n;
    }
    ()
}

fn trim_copy(text) { let t = text; t.trim(); t }

fn unit_info(unit_of_measure) {
    let unit = to_num(unit_of_measure);
    for info in global::UNIT_INFO { if unit != () && info[0] == unit { return info; } }
    ()
}

fn interface_mode_name(value) {
    if type_of(value) == "string" { return value; }
    let n = to_num(value);
    for pair in global::INTERFACE_MODES { if n != () && pair[0] == `${n}` { return pair[1]; } }
    value
}

// zhemi101ApplyInterfaceMode: a new mode forgets the scaling and takes the mode's units
fn apply_interface_mode(cache, mode, force) {
    let changed = cache.interfaceMode != mode;
    cache.interfaceMode = mode;
    if force || changed {
        for name in ["multiplier", "divisor", "summationFormatting", "demandFormatting", "unitOfMeasure", "meteringDeviceType"] { cache.remove(name); }
    }
    if force || changed || cache.unitOfMeasure == () {
        if mode == "electricity" { cache.unitOfMeasure = 0; } else if mode == "gas" || mode == "water" { cache.unitOfMeasure = 1; }
    }
    if force || changed || cache.meteringDeviceType == () {
        if mode == "electricity" { cache.meteringDeviceType = 0; } else if mode == "gas" { cache.meteringDeviceType = 1; } else if mode == "water" { cache.meteringDeviceType = 2; }
    }
    cache
}

// zhemi101ApplyStandardMeteringAttributes
fn apply_standard_attributes(cache, data) {
    let summation_formatting = data.summaFormatting ?? data.summationFormatting;
    for name in ["unitOfMeasure", "multiplier", "divisor", "demandFormatting", "meteringDeviceType"] {
        if data[name] != () { cache[name] = data[name]; }
    }
    if summation_formatting != () { cache.summationFormatting = summation_formatting; }
    cache
}

// zhemi101GetMeterConfig / zhemi101GetMeterConfigFromEntity: the cache, else the endpoint's
// attribute cache (`attribute(name)`), else the interface mode's defaults
fn meter_config(cache, state_mode, attribute) {
    let mode = cache.interfaceMode ?? state_mode;
    let default_unit = if mode == "electricity" { 0 } else if mode == "gas" || mode == "water" { 1 } else { () };
    let default_type = if mode == "electricity" { 0 } else if mode == "gas" { 1 } else if mode == "water" { 2 } else { () };
    #{
        interfaceMode: mode,
        unitOfMeasure: cache.unitOfMeasure ?? attribute.call("unitOfMeasure") ?? default_unit,
        meteringDeviceType: cache.meteringDeviceType ?? attribute.call("meteringDeviceType") ?? default_type,
        multiplier: cache.multiplier ?? attribute.call("multiplier") ?? 1,
        divisor: cache.divisor ?? attribute.call("divisor") ?? 1000,
        summationFormatting: cache.summationFormatting ?? attribute.call("summaFormatting"),
        demandFormatting: cache.demandFormatting ?? attribute.call("demandFormatting"),
    }
}

// zhemi101Scaling
fn scaling(config) {
    let multiplier = to_num(config.multiplier) ?? 1;
    let divisor = to_num(config.divisor) ?? 1000;
    let scale = if multiplier != 0 && divisor != 0 { js_number(multiplier) / js_number(divisor) } else { 1.0 };
    #{ multiplier: multiplier, divisor: divisor, scale: scale }
}

fn decimals_from_divisor(divisor) {
    let value = to_num(divisor);
    if value == () || value <= 0 { return 3; }
    let log10 = js_number(value).log();
    if log10.fraction() == 0.0 { log10.to_int() } else { 3 }
}

fn decimals_from_formatting(formatting, fallback) {
    let value = to_num(formatting);
    if value == () { fallback } else { value.to_int() & 0x07 }
}

// zhemi101NormalizeMeterValue: kWh / m³ (W / m³/h for a demand), rounded to the source's decimals
fn normalize(raw_value, config, is_demand) {
    let raw = to_num(raw_value);
    if raw == () || raw == global::UINT48_MAX { return (); }
    let info = unit_info(config.unitOfMeasure);
    if info == () { return (); }
    let factor = if is_demand && info[1] == "energy" { info[2] * 1000.0 } else { info[2] };
    let normalized = js_number(raw) * scaling(config).scale * factor;
    let source = decimals_from_formatting(if is_demand { config.demandFormatting } else { config.summationFormatting }, decimals_from_divisor(config.divisor));
    let extra = if factor == 1.0 { 0 } else if factor < 1.0 { (-factor.log()).ceiling().to_int() + 2 } else { 2 };
    precision_round(normalized, min(9, source + extra))
}

// zhemi101MeterKind
fn meter_kind(config) {
    let mode = config.interfaceMode;
    if mode == "electricity" { return "energy"; }
    if mode == "gas" || mode == "water" { return mode; }
    let device_type = to_num(config.meteringDeviceType);
    if device_type != () {
        let t = device_type.to_int() & 0x07;
        if t == 0 { return "energy"; }
        if t == 1 { return "gas"; }
        if t == 2 { return "water"; }
    }
    let info = unit_info(config.unitOfMeasure);
    if info != () && info[1] == "energy" { "energy" } else { () }
}

// `toLocaleString("en-US", {maximumFractionDigits: 12, useGrouping: false})`
fn locale_string(value) {
    let text = to_fixed(value, 12);
    while text.ends_with("0") { text.pop(); }
    if text.ends_with(".") { text.pop(); }
    text
}

// zhemi101FormatUnitSummationMax: exact for whole multipliers and divisors in kWh / m³
fn format_max(config, info) {
    let s = scaling(config);
    let whole = type_of(s.multiplier) == "i64" && type_of(s.divisor) == "i64" && s.multiplier > 0 && s.divisor > 0;
    if info[2] == 1.0 && whole && s.multiplier <= 32767 {
        let numerator = global::UINT48_MAX * s.multiplier;
        let integer = numerator / s.divisor;
        let remainder = numerator % s.divisor;
        if remainder == 0 { return `${integer}`; }
        let fraction = "";
        for i in 0..12 {
            if remainder == 0 { break; }
            remainder *= 10;
            fraction += `${remainder / s.divisor}`;
            remainder %= s.divisor;
        }
        while fraction.ends_with("0") { fraction.pop(); }
        return `${integer}.${fraction}`;
    }
    locale_string(global::UINT48_MAX * s.scale * info[2])
}

// zhemi101DenormalizeUnitSummation: the raw summation of a value in kWh / m³
fn denormalize(value, config) {
    let normalized = to_num(value);
    if normalized == () || normalized < 0 { throw `Invalid unit_summation value: ${js_string(value)}`; }
    let info = unit_info(config.unitOfMeasure);
    if info == () { throw "Cannot set unit_summation because unit of measure is not known yet"; }
    let s = scaling(config);
    let too_big = `unit_summation cannot exceed ${format_max(config, info)} with the current multiplier ${js_string(s.multiplier)} and divisor ${js_string(s.divisor)}`;
    if js_number(normalized) > global::UINT48_MAX * s.scale * info[2] { throw too_big; }
    let raw = js_number(normalized) / info[2] / s.scale;
    let rounded = math_round(raw);
    if !raw.is_finite() || rounded < 0 || rounded > global::UINT48_MAX { throw too_big; }
    rounded
}

// develco.fz.metering_zhemi101
fn fz_metering() {
    #{ cluster: "seMetering", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
        // zhemi101UpdateMeterConfigFromMessage
        let key = cache_key(msg.endpoint);
        let cache = store_get(meta, key) ?? #{};
        let data = msg.data;
        if data.develcoInterfaceMode != () {
            cache = apply_interface_mode(cache, interface_mode_name(data.develcoInterfaceMode), false);
        } else if cache.interfaceMode == () && meta.state.interface_mode != () {
            cache = apply_interface_mode(cache, meta.state.interface_mode, false);
        }
        cache = apply_standard_attributes(cache, data);
        store_put(meta, key, cache);
        let config = meter_config(cache, meta.state.interface_mode, |name| cluster_attribute_value(msg, "seMetering", name));

        let payload = #{};
        // zhemi101PublishMissingMeterConfig
        for field in [["unit_of_measure", config.unitOfMeasure], ["metering_device_type", config.meteringDeviceType],
                      ["multiplier", config.multiplier], ["divisor", config.divisor],
                      ["summation_formatting", config.summationFormatting], ["demand_formatting", config.demandFormatting]] {
            if field[1] != () && meta.state[field[0]] == () { payload[field[0]] = field[1]; }
        }
        let summation_formatting = data.summaFormatting ?? data.summationFormatting;
        if data.unitOfMeasure != () { payload.unit_of_measure = data.unitOfMeasure; }
        if data.meteringDeviceType != () { payload.metering_device_type = data.meteringDeviceType; }
        if summation_formatting != () { payload.summation_formatting = summation_formatting; }
        if data.demandFormatting != () { payload.demand_formatting = data.demandFormatting; }
        if data.multiplier != () { payload.multiplier = data.multiplier; }
        if data.divisor != () { payload.divisor = data.divisor; }
        let kind = meter_kind(config);
        if data.currentSummDelivered != () {
            let property = if kind == "energy" { "energy" } else if kind == "gas" { "gas" } else if kind == "water" { "water_consumed" } else { () };
            let value = normalize(data.currentSummDelivered, config, false);
            if property != () && value != () { payload[postfix_with_endpoint_name(property, msg, meta)] = value; }
        }
        if data.currentSummReceived != () && kind == "energy" {
            let value = normalize(data.currentSummReceived, config, false);
            if value != () { payload[postfix_with_endpoint_name("produced_energy", msg, meta)] = value; }
        }
        if data.instantaneousDemand != () {
            let property = if kind == "energy" { "power" } else if kind == "gas" || kind == "water" { "flow" } else { () };
            let value = normalize(data.instantaneousDemand, config, true);
            if property != () && value != () { payload[postfix_with_endpoint_name(property, msg, meta)] = value; }
        }
        if data.status != () {
            payload.battery_low = (data.status & 2) > 0;
            payload.check_meter = (data.status & 1) > 0;
        }
        payload
    } }
}

// develco.fz.pulse_configuration
fn fz_pulse_configuration() {
    #{ cluster: "seMetering", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
        let result = #{};
        if msg.data.develcoPulseConfiguration != () {
            result[postfix_with_endpoint_name("pulse_configuration", msg, meta)] = msg.data.develcoPulseConfiguration;
        }
        result
    } }
}

// develco.fz.interface_mode
fn fz_interface_mode() {
    #{ cluster: "seMetering", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
        let result = #{};
        if msg.data.develcoInterfaceMode != () {
            let mode = msg.data.develcoInterfaceMode;
            let name = ();
            for pair in global::INTERFACE_MODES { if pair[0] == `${mode}` { name = pair[1]; } }
            result[postfix_with_endpoint_name("interface_mode", msg, meta)] = name ?? mode;
        }
        if msg.data.status != () {
            result.battery_low = (msg.data.status & 2) > 0;
            result.check_meter = (msg.data.status & 1) > 0;
        }
        result
    } }
}

// zhemi101ReadMeteringConfiguration(entity), then `then(meta)`: the answer goes into the cache
fn read_configuration(endpoint, then) {
    zcl::read_then(zcl::read("seMetering", global::METERING_CONFIGURATION, #{ endpoint: endpoint }), |values, meta| {
        let key = cache_key(endpoint);
        store_put(meta, key, apply_standard_attributes(store_get(meta, key) ?? #{}, values));
        then.call(meta)
    })
}

// develco.tz.pulse_configuration
fn tz_pulse_configuration() {
    #{ key: ["pulse_configuration"],
       convert_set: |key, value, meta| #{
           actions: [zcl::write("seMetering", [["develcoPulseConfiguration", value]], local::develco())],
           state: #{ pulse_configuration: value } },
       convert_get: |key, meta| [zcl::read("seMetering", ["develcoPulseConfiguration"], local::develco())] }
}

// develco.tz.interface_mode_zhemi101: a new mode resets the cache to the mode's units, then the
// configuration is read again
fn tz_interface_mode() {
    #{ key: ["interface_mode"],
       convert_set: |key, value, meta| {
           let mode = ();
           for pair in global::INTERFACE_MODES { if pair[1] == value { mode = parse_int(pair[0]); } }
           // herdsman writes `undefined` for an unknown mode, which Node writes as 0
           let write = zcl::write("seMetering", [["develcoInterfaceMode", mode ?? 0]], local::develco());
           let endpoint = set_endpoint(meta);
           let set_cache = zcl::computed(|meta| {
               let key = cache_key(endpoint);
               store_put(meta, key, apply_interface_mode(store_get(meta, key) ?? #{}, value, true));
               []
           });
           #{ actions: [write, set_cache, read_configuration(endpoint, |meta| [])], state: #{ interface_mode: value } }
       },
       convert_get: |key, meta| {
           // some firmware answers with a manufacturer specific response that can't be parsed
           [zcl::optional(zcl::read("seMetering", ["develcoInterfaceMode"], local::develco())), read_configuration(set_endpoint(meta), |meta| [])]
       } }
}

// develco.tz.unit_summation_zhemi101: the configuration is read first
fn tz_unit_summation() {
    #{ key: ["unit_summation"],
       convert_set: |key, value, meta| {
           let endpoint = set_endpoint(meta);
           let cached = #{};
           for name in ["unitOfMeasure", "multiplier", "divisor"] { cached[name] = cluster_attribute_value(meta, "seMetering", name); }
           let state_mode = meta.state.interface_mode;
           read_configuration(endpoint, |meta| {
               let config = meter_config(store_get(meta, cache_key(endpoint)) ?? #{}, state_mode, |name| cached[name]);
               let raw = denormalize(value, config);
               #{ actions: [zcl::write("seMetering", [["develcoCurrentSummation", raw]], local::develco())], state: #{ unit_summation: to_num(value) } }
           })
       } }
}

device(#{
    zigbee_model: ["ZHEMI101"],
    model: "ZHEMI101",
    vendor: "Develco",
    description: "Energy/gas/water meter interface",
    endpoints: #{ "default": 2 },

    exposes: [
        e::energy().with_description("Normalized cumulative energy. Source units such as kWh or BTU are converted to kWh."),
        e::produced_energy().with_description("Normalized produced energy, when reported by the meter."),
        e::power().with_description("Normalized instantaneous demand. Source units such as kW or BTU/h are converted to W."),
        e::numeric("gas", access::STATE).with_unit("m³").with_description("Normalized cumulative gas volume. Source units are converted to cubic meters."),
        e::numeric("water_consumed", access::STATE).with_unit("m³").with_description("Normalized cumulative water volume. Source units are converted to cubic meters."),
        e::numeric("flow", access::STATE).with_unit("m³/h").with_description("Normalized volume flow rate for gas or water. Source units are converted to cubic meters per hour."),
        e::battery_low(),
        e::numeric("unit_of_measure", access::STATE).with_description("Raw ZigBee Smart Energy UnitOfMeasure attribute."),
        e::numeric("metering_device_type", access::STATE).with_description("Raw ZigBee Smart Energy MeteringDeviceType attribute."),
        e::numeric("summation_formatting", access::STATE).with_description("Raw ZigBee Smart Energy SummationFormatting attribute."),
        e::numeric("demand_formatting", access::STATE).with_description("Raw ZigBee Smart Energy DemandFormatting attribute."),
        e::numeric("multiplier", access::STATE).with_description("Raw ZigBee Smart Energy Multiplier attribute."),
        e::numeric("divisor", access::STATE).with_description("Raw ZigBee Smart Energy Divisor attribute."),
        e::numeric("pulse_configuration", access::ALL).with_description("Pulses per unit. Default 1000 imp/kWh for electricity. Range 0 to 65535").with_value_min(0).with_value_max(65535),
        e::enum_("interface_mode", access::ALL, ["electricity", "gas", "water", "kamstrup-kmp", "linky", "IEC62056-21", "DSMR-2.3", "DSMR-4.0"]).with_description("Operating mode/probe"),
        e::numeric("unit_summation", access::SET).with_description("Sets the meter summation in the normalized published unit: kWh for energy meters and m³ for gas/water meters.").with_value_min(0).with_value_max(9007199254740991),
        e::binary("check_meter", access::STATE, true, false).with_description("Is true if communication problem with meter is experienced"),
    ],

    from_zigbee: [
        fz_metering(),
        fz_pulse_configuration(),
        fz_interface_mode(),
    ],
    to_zigbee: [
        tz_pulse_configuration(),
        tz_interface_mode(),
        tz_unit_summation(),
    ],

    extend: [
        develco::gen_basic_cluster(),
        develco::read_gen_basic_primary_versions(),
        develco::se_metering_cluster(),
    ],

    configure: [
        zcl::bind("seMetering", #{ endpoint: 2 }),
        zcl::report("seMetering", "instantaneousDemand", 5, 3600, 1, #{ endpoint: 2 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 2 }),
        read_configuration(2, |meta| []),
    ],
});
