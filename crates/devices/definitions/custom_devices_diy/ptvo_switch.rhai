// Custom devices (DiY) ptvo.switch — Multi-functional device
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "ptvo.switch").
// The endpoints and exposes follow the device's endpoints and the configuration text configure
// reads from genBasic attribute 32768 (kept as `device.meta.device_config`).

import "local";

// herdsman's `infoLookup`: the value name of a unit
fn info_name(unit) { local::ptvo_unit_name(unit) }

// ptvoGetMetaOption(device, "device_config", "")
fn device_config(device) {
    if is_dummy_device(device) || device.meta == () { return ""; }
    device.meta.device_config ?? ""
}

// the lines of the configuration (`split(/[\r\n]+/)`; an empty line never matches an endpoint)
fn config_lines(config) {
    let text = js_text(config);
    text.replace("\r", "\n");
    text.split("\n")
}

// `epConfig.match(/^([0-9A-F]+)/)` read as hexadecimal, `()` without a match
fn config_endpoint(line) {
    let m = regex_match(`^([0-9A-F]+)`, line);
    if m == () { () } else { js_parse_int(m[0], 16) }
}

// `endpointList[name] = id` on a `[[name, id]]` list (a name keeps its place)
fn set_endpoint_name(list, name, id) {
    for i in 0..list.len() {
        if list[i][0] == name { list[i][1] = id; return list; }
    }
    list.push([name, id]);
    list
}

// definition.endpoint(device)
fn ptvo_endpoints(device) {
    let list = [];
    let config = device_config(device);
    let count = 0;
    if device.endpoints != () {
        for ep in device.endpoints {
            list = set_endpoint_name(list, `l${ep.id}`, ep.id);
            count += 1;
        }
    }
    if config == "" {
        if count == 0 {
            // fallback code
            for id in [1, 2, 3, 4, 5, 6, 7, 8] { list = set_endpoint_name(list, `l${id}`, id); }
        }
    } else {
        for line in config_lines(config) {
            let id = config_endpoint(line);
            if id == () { continue; }
            list = set_endpoint_name(list, `l${js_string(id)}`, id.to_int());
        }
    }
    set_endpoint_name(list, "action", 1)
}

fn has_cluster(ep, cluster) { cluster in ep.input_clusters }
fn has_any_cluster(ep, cluster) { cluster in ep.input_clusters || cluster in ep.output_clusters }

// ptvoAddStandardExposes(endpoint, expose, options, deviceOptions): `#{ exposes, battery, action }`
fn standard_exposes(ep, options) {
    let name = `l${ep.id}`;
    let r = #{ exposes: [], battery: false, action: false };
    if has_cluster(ep, 768) { // lightingColorCtrl
        r.exposes.push(e::light().with_brightness().with_color(["xy"]).with_endpoint(name));
        options.exposed_onoff = true;
        options.exposed_analog = true;
    } else if has_cluster(ep, 8) { // genLevelCtrl
        r.exposes.push(e::light().with_brightness().with_endpoint(name));
        options.exposed_onoff = true;
        options.exposed_analog = true;
    }
    if has_cluster(ep, 6) && options.exposed_onoff != true {
        r.exposes.push(e::switch_().with_endpoint(name));
    }
    if has_any_cluster(ep, 12) && options.exposed_analog != true { // genAnalogInput
        r.exposes.push(e::text(name, access::ALL).with_endpoint(name).with_property(name).with_description("State or sensor value"));
    }
    if has_cluster(ep, 1026) { r.exposes.push(e::temperature().with_endpoint(name)); }
    if has_cluster(ep, 1029) { r.exposes.push(e::humidity().with_endpoint(name)); }
    if has_cluster(ep, 1027) { r.exposes.push(e::pressure().with_endpoint(name)); }
    if has_cluster(ep, 1024) { r.exposes.push(e::illuminance().with_endpoint(name)); }
    if has_cluster(ep, 1037) { r.exposes.push(e::co2()); }
    if has_cluster(ep, 1066) { r.exposes.push(e::pm25()); }
    if has_cluster(ep, 2820) { // haElectricalMeasurement may expose only one value defined explicitly
        if !(options.exposed_voltage == true || options.exposed_current == true || options.exposed_power == true) {
            r.exposes.push(e::voltage().with_endpoint(name));
            r.exposes.push(e::current().with_endpoint(name));
            r.exposes.push(e::power().with_endpoint(name));
        }
    }
    if has_cluster(ep, 1794) && options.exposed_energy != true { r.exposes.push(e::energy().with_endpoint(name)); }
    if has_cluster(ep, 1) { r.battery = true; }
    // genMultistateInput, also when only its attributes are cached
    if has_any_cluster(ep, 18) || (ep.cached_attributes ?? #{}).genMultistateInput != () { r.action = true; }
    r
}

// the binary expose of a GPIO state (`#` and a letter)
fn gpio_state(kind) {
    let binary = |name, label, description| e::binary(name, access::STATE, true, false).with_label(label).with_description(description);
    switch kind {
        "g" => e::gas(),
        "n" => binary.call("noise_detected", "Noise detected", "Indicates whether the device detected noise"),
        "o" => e::occupancy(),
        "p" => binary.call("presence", "Presence", "Indicates whether the device detected presence"),
        "m" => e::smoke(),
        "s" => binary.call("sos", "SOS", "SOS alarm"),
        "t" => e::tamper(),
        "v" => binary.call("vibration", "Vibration", "Indicates whether the device detected vibration"),
        "w" => e::water_leak(),
        _ => e::contact(), // 'c'
    }
}

// the numeric expose of an analog value: `id` its name (a unit and an index), `description`,
// `unit` as configured; `#{ expose, options }`
fn analog_value(ep_name, access_type, id, description, unit, options) {
    let name = ();
    let index = ();
    let digits = regex_match(`(\d+)$`, id);
    if id.starts_with("mcpm") || id.starts_with("ncpm") {
        name = id.sub_string(0, 4) + js_text(js_parse_int(id.sub_string(4, 1), 16));
    } else if digits != () {
        index = digits[0];
        id = id.sub_string(0, id.len() - index.len());
    }
    // analog value
    // 1: value name (if empty, use the EP name)
    // 2: description (if empty or undefined, use the value name)
    // 3: units (if undefined, use the key name)
    let lookup = info_name(id);
    if name == () { name = lookup; }
    if name == () && js_truthy(index) { name = `val${index}`; }
    if js_truthy(name) { options[`exposed_${name}`] = true; }
    name = if name == () { ep_name } else { `${name}_${ep_name}` };
    if description == "" {
        if js_truthy(lookup) { description = lookup; description.replace("_", " "); }
        else { description = "Sensor value"; }
    }
    let first = description.sub_string(0, 1);
    first.make_upper();
    description = first + description.sub_string(1);
    if js_truthy(index) { description = `${description} ${index}`; }
    if unit == "" && js_truthy(lookup) { unit = id; }
    options.exposed_analog = true;
    let expose = e::numeric(name, access_type).with_value_min(-9999999).with_value_max(9999999).with_value_step(1)
        .with_description(description).with_unit(unit);
    #{ expose: expose, options: options }
}

// the lines of the configuration, `NN<rest>` sorted, with the device's other endpoints as `NN`
fn sorted_config(device, config) {
    let listed = [];
    let sorted = [];
    for line in config_lines(config) {
        let id = config_endpoint(line);
        if id == () { continue; }
        let id2 = if id < 10 { `0${js_string(id)}` } else { js_string(id) };
        let m = regex_match(`^[0-9A-F]+`, line);
        sorted.push(id2 + line.sub_string(m[0].len()));
        listed.push(id);
    }
    for ep in device.endpoints {
        if listed.contains(ep.id) { continue; }
        sorted.push(if ep.id < 10 { `0${ep.id}` } else { `${ep.id}` });
    }
    sorted.sort();
    sorted
}

// the exposes of a device that sent its configuration
fn config_exposes(device, config, r) {
    let sorted = sorted_config(device, config);
    let ep_options = #{};
    for i in 0..sorted.len() {
        let line = sorted[i];
        let id = js_parse_int(line.sub_string(0, 2));
        line = line.sub_string(2);
        let ep_name = `l${js_string(id)}`;
        let access_type = switch line.sub_string(0, 1) { "W" | "*" => access::STATE_SET, _ => access::STATE };
        let value_config = line.sub_string(1);
        let items = if value_config == "" { [] } else { value_config.split(",") };
        let value_id = if items.len() > 0 { items[0] } else { "" };
        let description = if items.len() > 1 { items[1] } else { "" };
        let unit = if items.len() > 2 { items[2] } else { "" };
        if ep_options[ep_name] == () { ep_options[ep_name] = #{}; }
        let options = ep_options[ep_name];
        if value_id == "*" {
            // GPIO output (Generic)
            options.exposed_onoff = true;
            r.exposes.push(e::switch_().with_endpoint(ep_name));
        } else if value_id == "#" {
            // GPIO state (contact, gas, noise, occupancy, presence, smoke, sos, tamper, vibration, water leak)
            options.exposed_onoff = true;
            r.exposes.push(gpio_state(description).with_property("state").with_endpoint(ep_name));
        } else if items.len() > 0 {
            let a = analog_value(ep_name, access_type, value_id, description, unit, options);
            r.exposes.push(a.expose);
            options = a.options;
        }
        ep_options[ep_name] = options;
        let next = if i + 1 < sorted.len() { sorted[i + 1] } else { "-1" };
        if js_parse_int(next.sub_string(0, 2)) != id {
            if id.is_nan { continue; }
            let ep = device.get_endpoint(id.to_int());
            if ep == () { continue; }
            let s = standard_exposes(ep, options);
            r.exposes += s.exposes;
            r.battery = r.battery || s.battery;
            r.action = r.action || s.action;
        }
    }
    r
}

// definition.exposes(device, options)
fn ptvo_exposes(device) {
    let r = #{ exposes: [], battery: false, action: false };
    let config = device_config(device);
    if config == "" || is_dummy_device(device) {
        if !is_dummy_device(device) {
            for ep in device.endpoints {
                let s = standard_exposes(ep, #{});
                r.exposes += s.exposes;
                r.battery = r.battery || s.battery;
                r.action = r.action || s.action;
            }
        } else {
            // fallback code
            for id in [1, 2, 3, 4, 5, 6, 7, 8] {
                let name = `l${id}`;
                r.exposes.push(e::text(name, access::ALL).with_endpoint(name).with_property(name).with_description("State or sensor value"));
                r.exposes.push(e::switch_().with_endpoint(name));
            }
        }
    } else {
        // device configuration description from a device
        r = config_exposes(device, config, r);
    }
    if r.action { r.exposes.push(e::action(["single", "double", "triple", "hold", "release"])); }
    if r.battery { r.exposes.push(e::battery()); }
    r.exposes
}

// fzLocal.humidity2: fz.humidity, calibrated in the converter, per endpoint
fn fz_humidity2() {
    #{ cluster: "msRelativeHumidity", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let humidity = calibrate_and_precision_round_options(js_number(msg.data.measuredValue) / 100.0, meta.options, "humidity");
           // https://github.com/Koenkk/zigbee2mqtt/issues/798
           // Sometimes the sensor publishes non-realistic vales, it should only publish message
           // in the 0 - 100 range, don't produce messages beyond these values.
           if humidity >= 0 && humidity <= 100 {
               let r = #{};
               r[postfix_with_endpoint_name("humidity", msg, meta)] = humidity;
               r
           }
       } }
}

// fzLocal.pressure2: fz.pressure, calibrated in the converter, per endpoint
fn fz_pressure2() {
    #{ cluster: "msPressureMeasurement", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let pressure = 0;
           if msg.data.scaledValue != () {
               let scale = cluster_attribute_value(msg, "msPressureMeasurement", "scale");
               pressure = js_number(msg.data.scaledValue) / (10.0 ** js_number(scale)) / 100.0; // convert to hPa
           } else {
               pressure = msg.data.measuredValue;
           }
           let r = #{};
           r[postfix_with_endpoint_name("pressure", msg, meta)] = calibrate_and_precision_round_options(pressure, meta.options, "pressure");
           r
       } }
}

// fzLocal.illuminance2: fz.illuminance, calibrated in the converter, per endpoint
fn fz_illuminance2() {
    #{ cluster: "msIlluminanceMeasurement", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let illuminance = js_number(msg.data.measuredValue);
           let lux = if illuminance == 0.0 { 0.0 } else { 10.0 ** ((illuminance - 1.0) / 10000.0) };
           let r = #{};
           r[postfix_with_endpoint_name("illuminance", msg, meta)] = calibrate_and_precision_round_options(lux, meta.options, "illuminance");
           r
       } }
}

// tzLocal.ptvo_on_off: tz.on_off, read only from an endpoint with genOnOff
fn tz_ptvo_on_off() {
    #{ key: ["state"],
       convert_set: |key, value, meta| tz::on_off().convert_set(key, value, meta),
       convert_get: |key, meta| {
           if !meta.is_group && local::supports_cluster(meta, local::set_endpoint(meta), 6) {
               tz::on_off().convert_get(key, meta)
           } else {
               []
           }
       } }
}

// tzLocal.ptvo_switch_light_brightness: tz.light_onoff_brightness on an endpoint with genLevelCtrl,
// brightness 0 as off
fn tz_ptvo_light_brightness() {
    #{ key: ["brightness", "brightness_percent", "transition"],
       options: [e::transition()],
       convert_set: |key, value, meta| {
           if key == "transition" { return []; }
           if meta.is_group { throw "Not an endpoint"; }
           if !local::supports_cluster(meta, local::set_endpoint(meta), 8) {
               throw "LevelControl not supported on this endpoint.";
           }
           let m = meta;
           let brightness = ();
           if m.message.brightness != () {
               brightness = js_number(m.message.brightness);
           } else if m.message.brightness_percent != () {
               brightness = math_round(js_number(m.message.brightness_percent) * 2.55);
           }
           if brightness != () && brightness == 0 {
               m.message.state = "off";
               m.message.brightness = 1;
           }
           tz::light_onoff_brightness().convert_set(key, value, m)
       },
       convert_get: |key, meta| {
           if meta.is_group { throw "Not an endpoint"; }
           if !local::supports_cluster(meta, local::set_endpoint(meta), 8) {
               throw "LevelControl not supported on this endpoint.";
           }
           tz::light_onoff_brightness().convert_get(key, meta)
       } }
}

const ELECTRICAL_FACTORS = #{
    dcCurrentDivisor: 1000, dcCurrentMultiplier: 1, dcPowerDivisor: 10, dcPowerMultiplier: 1,
    dcVoltageDivisor: 100, dcVoltageMultiplier: 1, acVoltageDivisor: 100, acVoltageMultiplier: 1,
    acCurrentDivisor: 1000, acCurrentMultiplier: 1, acPowerDivisor: 1, acPowerMultiplier: 1,
};

// configure: the configuration text into the device's meta (a failed read is ignored), then the
// divisors of the electrical and metering values
fn ptvo_configure() {
    zcl::computed(|meta| {
        let actions = [];
        if meta.device.get_endpoint(1) != () {
            actions.push(zcl::read_then(zcl::read("genBasic", [32768], #{ endpoint: 1 }), |values, meta| {
                if meta.error != () || values == () { return []; }
                [zcl::set_device_meta("device_config", values["32768"])]
            }, #{ on_failure: "continue" }));
        }
        for ep in meta.device.endpoints {
            if 2820 in ep.input_clusters {
                actions.push(zcl::save_attributes("haElectricalMeasurement", global::ELECTRICAL_FACTORS, #{ endpoint: ep.id }));
            }
            if 1794 in ep.input_clusters {
                actions.push(zcl::save_attributes("seMetering", #{ divisor: 1000, multiplier: 1 }, #{ endpoint: ep.id }));
            }
        }
        actions
    })
}

device(#{
    zigbee_model: ["ptvo.switch"],
    model: "ptvo.switch",
    vendor: "Custom devices (DiY)",
    description: "Multi-functional device",
    endpoints: |device| ptvo_endpoints(device),
    multi_endpoint: true,

    exposes: |device, options| ptvo_exposes(device),

    from_zigbee: [
        fz::battery(),
        fz::on_off(),
        local::fz_ptvo_multistate_action(),
        local::fz_ptvo_switch_uart(),
        local::fz_ptvo_analog_input(),
        fz::brightness(),
        fz::temperature(),
        fz_humidity2(),
        fz_pressure2(),
        fz_illuminance2(),
        fz::electrical_measurement(),
        fz::metering(),
        fz::co2(),
        fz::color_colortemp(),
    ],
    to_zigbee: [
        local::tz_ptvo_switch_trigger(),
        local::tz_ptvo_switch_uart(),
        local::tz_ptvo_analog_input(),
        tz_ptvo_light_brightness(),
        tz_ptvo_on_off(),
        tz::light_color(),
    ],

    configure: [ptvo_configure()],
});
