// Ubisys LD6 — LED controller
// Port of the zigbee-herdsman-converters definition (src/devices/ubisys.ts, "LD6").
//
// The LD6 drives one to six output channels. How many lights it presents, and whether each is
// monochrome, tunable white or full colour, is decided by the output configuration written to
// the device, so both the endpoints and the exposes are derived from it: every endpoint with
// On/Off and Level Control is a light. The three configurable inputs are endpoints 2 to 4.
// `output_configuration` logs its hint to re-interview when the write is sent (herdsman: once
// it succeeded).

import "local";

device(#{
    zigbee_model: ["LD6"],
    model: "LD6",
    vendor: "Ubisys",
    description: "LED controller",
    ota: true,

    exposes: |device, options| {
        let lights = light_endpoints(device);
        // A unit wired as a single light is exposed without an endpoint suffix, like any other
        // single-light device; only units presenting several lights get suffixes. With a dummy
        // device, for the generated documentation, the most capable output is shown.
        let channels = [];
        if lights.is_empty() {
            channels.push(#{});
        }
        for (id, index) in lights {
            channels.push(#{ id: id, names: if lights.len() > 1 { [`l${index + 1}`] } else { () } });
        }
        let result = [];
        for channel in channels {
            result += light_exposes(device, channel.id, channel.names);
        }
        result
    },

    from_zigbee: [fz_ballast_configuration(), local::fz_configure_device_setup(), fz_output_configuration()],
    to_zigbee: [tz::ballast_config(), local::tz_configure_device_setup(), tz_output_configuration()],
    endpoints: |device| {
        // A unit presenting a single light gets no named light endpoint, so its state is
        // published unsuffixed like any other single-light device. Naming it would suffix every
        // property, since multiEndpointSkip cannot be used here: multi-output units need them.
        let map = [];
        let lights = light_endpoints(device);
        if lights.len() > 1 {
            for (id, index) in lights {
                map.push([`l${index + 1}`, id]);
            }
        }
        map + [["s1", 2], ["s2", 3], ["s3", 4]]
    },
    multi_endpoint: true,

    extend: [
        // m.light()'s converters; the exposes are the function's above, for the endpoints the
        // device has (m.light's endpointNames are fixed when the definition is built), and its
        // configure is the first step of the configure below. The range is a placeholder; each
        // endpoint's own colorTempPhysicalMin / Max is read during configure.
        without_configure(without_exposes(light(#{ color: true, color_temp: #{ range: [153, 500] } }))),
        local::device_setup_cluster(),
        commands_on_off(#{ endpoint_names: ["s1", "s2", "s3"] }),
        commands_level_ctrl(#{ endpoint_names: ["s1", "s2", "s3"] }),
        commands_scenes(#{ endpoint_names: ["s1", "s2", "s3"] }),
        identify(),
    ],

    configure: [
        // m.light's configure: the colour attributes the exposes are derived from
        zcl::set_power_source_when_unknown("Mains (single phase)"),
        zcl::computed(|meta| read_colors(meta.device)),
        zcl::computed(|meta| configure_lights(meta.device)),
    ],
});

// colorCapabilities (0x400A) bitmap: 1 HueSat, 2 EnhancedHue, 4 ColourLoop, 8 XY, 16 ColourTemp.
// This is what separates a tunable-white output from a full-colour one; the cluster list cannot,
// since cluster 0x0300 is present for every colour mode.
fn capability_xy() { 8 }
fn capability_color_temp() { 16 }

// Used until configure has read colorTempPhysicalMin / Max from the device
fn color_temp_fallback() { [153, 500] }

// ubisysLd6LightEndpoints: the endpoints with On/Off and Level Control, ascending
fn light_endpoints(device) {
    if is_dummy_device(device) {
        return [];
    }
    let ids = [];
    for ep in device.endpoints {
        if 6 in ep.input_clusters && 8 in ep.input_clusters {
            ids.push(ep.id);
        }
    }
    ids.sort();
    ids
}

// ubisysLd6ColorCapabilities
fn color_capabilities(device, id) {
    if is_dummy_device(device) {
        return 0;
    }
    let endpoint = device.get_endpoint(id);
    if endpoint == () || !(0x0300 in endpoint.input_clusters) {
        return 0;
    }
    let capabilities = cluster_attribute_value(endpoint, "lightingColorCtrl", "colorCapabilities");
    // Until configure has read the attribute, assume colour temperature: per the technical
    // reference a colour-capable output is either device type 0x010C (colour temperature) or
    // 0x010D (extended colour), and both support it, while xy is specific to 0x010D.
    if is_number(capabilities) { capabilities } else { capability_color_temp() }
}

// ubisysLd6ColorTempRange
fn color_temp_range(device, id) {
    let fallback = color_temp_fallback();
    if is_dummy_device(device) {
        return fallback;
    }
    let endpoint = device.get_endpoint(id);
    let cached = |a| if endpoint == () { () } else { cluster_attribute_value(endpoint, "lightingColorCtrl", a) };
    let min = cached.call("colorTempPhysicalMin");
    let max = cached.call("colorTempPhysicalMax");
    [
        if is_number(min) && min > 0 { min } else { fallback[0] },
        if is_number(max) && max > 0 { max } else { fallback[1] },
    ]
}

// The light, effect, power on behavior and ballast of one output (`id` () on the dummy device)
fn light_exposes(device, id, names) {
    let capabilities = if id == () { capability_xy() | capability_color_temp() } else { color_capabilities(device, id) };
    let xy = (capabilities & capability_xy()) != 0;
    let color_temp = (capabilities & capability_color_temp()) != 0;
    let range = if id == () { color_temp_fallback() } else { color_temp_range(device, id) };
    let light = e::light().with_brightness();
    if color_temp {
        light = light.with_color_temp(range).with_color_temp_startup(range);
    }
    if xy {
        light = light.with_color(["xy"]);
    }
    let effects = ["blink", "breathe", "okay", "channel_change", "finish_effect", "stop_effect"];
    if xy {
        effects += ["colorloop", "stop_colorloop"];
    }
    let effect = e::enum_("effect", access::SET, effects)
        .with_description("Triggers an effect on the light (e.g. make light blink for a few seconds)");
    // every light endpoint carries its own ballast configuration
    let minimum = e::numeric("ballast_minimum_level", access::ALL).with_value_min(1).with_value_max(254)
        .with_description("Specifies the minimum light output of the ballast");
    let maximum = e::numeric("ballast_maximum_level", access::ALL).with_value_min(1).with_value_max(254)
        .with_description("Specifies the maximum light output of the ballast");
    e::expose_endpoints(light, names)
        + e::expose_endpoints(effect, names)
        + e::expose_endpoints(e::power_on_behavior(["off", "on", "toggle", "previous"]), names)
        + e::expose_endpoints(minimum, names)
        + e::expose_endpoints(maximum, names)
}

// light.configure: each colour endpoint's capabilities and temperature range (failures ignored)
fn read_colors(device) {
    let actions = [];
    for ep in device.endpoints {
        if 0x0300 in ep.input_clusters {
            let on = #{ endpoint: ep.id };
            actions.push(zcl::attempt([
                zcl::read("lightingColorCtrl", ["colorCapabilities"], on),
                zcl::read("lightingColorCtrl", ["colorTempPhysicalMin", "colorTempPhysicalMax"], on),
            ], []));
        }
    }
    actions
}

fn configure_lights(device) {
    let actions = [];
    for id in light_endpoints(device) {
        let on = #{ endpoint: id };
        actions += [
            zcl::bind("genOnOff", on),
            zcl::bind("genLevelCtrl", on),
            zcl::report("genOnOff", "onOff", 0, 3600, 0, on),
            zcl::report("genLevelCtrl", "currentLevel", 1, 3600, 1, on),
            // the ballast and start-up exposes: these attributes are read, not reported
            zcl::read("lightingBallastCfg", ["minLevel", "maxLevel"], on),
            zcl::read("genOnOff", ["startUpOnOff"], on),
        ];
        if (color_capabilities(device, id) & capability_color_temp()) != 0 {
            actions.push(zcl::read("lightingColorCtrl", ["startUpColorTemperature"], on));
        }
    }
    actions
}

// ubisys.fz.ld6_ballast_configuration: fz.lighting_ballast_configuration with the keys
// postfixed by the endpoint, so the outputs don't overwrite each other's
fn fz_ballast_configuration() {
    #{ cluster: "lightingBallastCfg", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let result = #{};
           if msg.data.minLevel != () {
               result[postfix_with_endpoint_name("ballast_minimum_level", msg, meta)] = msg.data.minLevel;
           }
           if msg.data.maxLevel != () {
               result[postfix_with_endpoint_name("ballast_maximum_level", msg, meta)] = msg.data.maxLevel;
           }
           result
       } }
}

// OutputConfigurations (manuSpecificUbisysDeviceSetup 0x0010) is an array of six raw entries, one
// per physical output channel, six bytes each, little-endian (LD6 technical reference, section
// 6.13.3.4):
//
//   byte 0   high nibble: application endpoint, low nibble: output function
//   byte 1   relative luminous flux; 0x00 and 0xFF mark an unconfigured channel
//   byte 2-3 CIE 1931 x, uint16
//   byte 4-5 CIE 1931 y, uint16
//
// Decoded into {endpoint, function, flux, x, y, used} so that callers work in colour coordinates
// rather than bytes. Raw six-byte arrays are still accepted on write, which is how the reference
// configurations in the manual are expressed.
fn output_functions() {
    ["mono", "cool_white", "warm_white", "red", "green", "blue", "amber", "turquoise", "violet", "free"]
}

// ubisysLd6DecodeOutputChannel
fn decode_channel(raw) {
    let bytes = local::bytes_of(raw);
    if bytes.len() < 6 {
        return ();
    }
    let x = bytes[2] | (bytes[3] << 8);
    let y = bytes[4] | (bytes[5] << 8);
    let function = bytes[0] & 0x0f;
    let endpoint = bytes[0] >> 4;
    let functions = output_functions();
    #{
        endpoint: endpoint,
        function: if function < functions.len() { functions[function] } else { function },
        flux: bytes[1],
        // The primary coordinates only apply to full-colour and tunable-white channels; a
        // monochrome or unassigned channel leaves them at 0xFFFF.
        x: if x == 0xffff { () } else { math_round(x.to_float() / 65536.0 * 10000.0) / 10000.0 },
        y: if y == 0xffff { () } else { math_round(y.to_float() / 65536.0 * 10000.0) / 10000.0 },
        // An unassigned channel has an endpoint of 0; the valid endpoints are 1 and 5..9.
        used: endpoint != 0,
    }
}

// ubisysLd6EncodeOutputChannel
fn encode_channel(channel) {
    // Raw six-byte entries are passed through unchanged.
    if type_of(channel) == "array" {
        return channel;
    }
    let function = if is_number(channel.function) { channel.function } else { output_functions().index_of(channel.function) };
    if function < 0 {
        throw `ubisys: unknown LD6 output function '${js_string(channel.function)}'`;
    }
    let endpoint = local::js_int(channel.endpoint) & 0x0f;
    let flux = if channel.flux == () { 0xff } else { local::js_int(channel.flux) };
    // x / y are accepted either as CIE coordinates (0..1) or as the raw uint16.
    let scale = |v| if v == () { 0xffff } else if js_number(v) <= 1.0 { local::js_int(math_round(js_number(v) * 65536.0)) } else { local::js_int(v) };
    let x = scale.call(channel.x);
    let y = scale.call(channel.y);
    [(endpoint << 4) | local::js_int(function), flux & 0xff, x & 0xff, (x >> 8) & 0xff, y & 0xff, (y >> 8) & 0xff]
}

// ubisys.fz.output_configuration
fn fz_output_configuration() {
    #{ cluster: "manuSpecificUbisysDeviceSetup", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let result = #{};
           if msg.data.outputConfigurations != () {
               let channels = [];
               for raw in msg.data.outputConfigurations {
                   let channel = decode_channel(raw);
                   if channel != () { channels.push(channel); }
               }
               result.output_configuration = #{ channels: channels };
           }
           if msg.data.outputEndpoints != () {
               // a bitmap16: a bit per application endpoint that the output configuration may assign
               let bitmap = msg.data.outputEndpoints;
               let endpoints = [];
               for bit in 0..16 {
                   if (bitmap & (1 << bit)) != 0 { endpoints.push(bit); }
               }
               result.output_endpoints = endpoints;
           }
           result
       } }
}

// ubisys.tz.output_configuration
fn tz_output_configuration() {
    #{ key: ["output_configuration"],
       convert_set: |key, value, meta| {
           let channels = value.channels;
           if type_of(channels) != "array" || channels.len() != 6 {
               throw "ubisys: LD6 output_configuration requires a 'channels' array of exactly six entries";
           }
           let elements = [];
           for channel in channels { elements.push(encode_channel(channel)); }
           // The device re-enumerates its application endpoints after this write. A re-interview
           // picks up the new endpoints and a reconfigure then reads their colour capabilities.
           log_info(`ubisys: LD6 output configuration written, re-interview and then reconfigure '${meta.options.friendly_name}' to pick up the new lights`);
           // The device rejects a plain write of this array-of-raw attribute; it expects the
           // same structured write that the input attributes use.
           [zcl::write_structured("manuSpecificUbisysDeviceSetup", [
               #{ attribute: "outputConfigurations", selector: #{}, type: 0x48, value: #{ elementType: 0x41, elements: elements } },
           ], local::setup_options())]
       },
       convert_get: |key, meta| [
           zcl::read("manuSpecificUbisysDeviceSetup", [0x0010, 0x0011], local::setup_options()),
       ] }
}
