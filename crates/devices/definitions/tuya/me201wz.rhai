// Tuya ME201WZ — Water level sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ME201WZ").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_kyyu8rbj" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_mxujdmxo" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_kyyu8rbj" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_7uqwvoua" },
    ],
    model: "ME201WZ",
    vendor: "Tuya",
    description: "Water level sensor",
    version: "0.0.1",
    white_label: [
        #{ vendor: "Tuya", model: "ME202WZ", description: "Water level sensor", fingerprint: [#{ manufacturer_name: "_TZE284_mxujdmxo" }] },
    ],

    options: [
        e::binary("filter_level_jumps", access::SET, true, false).with_description("Ignore false echoes by dropping levels jumping more than 5 cm, unless read steadily for 12 hours. Leave disabled for small or fast-changing tanks (e.g. filled by a pump) where the level would get stuck. Levels below zero, or above an exposed installation height, are always dropped (default false)."),
    ],

    exposes: |device, options| {
        let exposes = [
            e::enum_("liquid_state", access::STATE, ["low", "normal", "high"]).with_description("Liquid level status"),
            e::numeric("liquid_level_percent", access::STATE).with_unit("%").with_description("Liquid level ratio"),
            e::numeric("liquid_depth", access::STATE).with_unit("m").with_description("Liquid depth"),
            e::voltage().with_description("Power supply voltage").with_category("diagnostic"),
            e::numeric("max_set", access::STATE_SET).with_unit("%").with_description("Liquid maximum percentage").with_category("config").with_value_min(0).with_value_max(100).with_value_step(1),
            e::numeric("min_set", access::STATE_SET).with_unit("%").with_description("Liquid minimum percentage").with_category("config").with_value_min(0).with_value_max(100).with_value_step(1),
        ];
        if is_dummy_device(device) || device.manufacturer_name == "_TZE284_mxujdmxo" {
            exposes += [
                e::numeric("liquid_depth_max", access::STATE_SET).with_unit("m").with_description("Maximum liquid depth, from the tank bottom up to the full level (the level percentage is relative to it)").with_category("config").with_value_min(0.1).with_value_max(10).with_value_step(0.01),
            ];
        } else {
            exposes += [
                e::numeric("liquid_depth_max", access::STATE_SET).with_unit("m").with_description("Maximum liquid depth, from the tank bottom up to the full level (the level percentage is relative to it)").with_category("config").with_value_min(0.1).with_value_max(5).with_value_step(0.01),
                e::numeric("installation_height", access::STATE_SET).with_unit("m").with_description("Distance from sensor to bottom of the tank").with_category("config").with_value_min(0.1).with_value_max(5).with_value_step(0.01),
            ];
        }
        exposes += [
            e::binary("relay_switch", access::STATE_SET, "ON", "OFF").with_category("config"),
            e::enum_("pump_mode", access::STATE_SET, ["supply", "drainage"]).with_category("config"),
            e::enum_("pump_control", access::STATE_SET, ["auto", "manual"]).with_category("config"),
            e::text("version", access::STATE).with_category("diagnostic"),
        ];
        exposes
    },

    extend: [
        force_power_source("Mains (single phase)"),
        tuya::base(#{ force_time_updates: true, query_on_configure: true }),
        tuya::datapoints([
            // the level: state, depth and percentage are filtered together, once per message
            [1, (), #{ from: |v, meta| me201wz_level(1, meta) }],
            [2, (), #{ from: |v, meta| me201wz_level(2, meta) }],
            [5, "voltage", "divideBy10"],
            [7, "max_set", "raw"],
            [8, "min_set", "raw"],
            [19, "installation_height", #{
                from: "divideBy100",
                // newer firmware takes the setting on datapoint 115
                to: |v, meta| [me201wz_setting(115, v), me201wz_setting(19, v)],
            }],
            [21, "liquid_depth_max", #{
                from: "divideBy100",
                // newer firmware takes the setting on datapoint 116
                to: |v, meta| [me201wz_setting(116, v), me201wz_setting(21, v)],
            }],
            [22, (), #{ from: |v, meta| me201wz_level(22, meta) }],
            [24, "relay_switch", "onOff"],
            [101, "pump_mode", "pumpMode"],
            [102, "pump_control", "pumpControl"],
            [103, "version", "raw"],
            [114, (), #{ from: |v, meta| me201wz_level(114, meta) }],  // the depth of firmware ME201Z.x
            [115, "installation_height", "divideBy100"],
            [116, "liquid_depth_max", "divideBy100"],
        ]),
    ],
});

fn me201wz_setting(dp, v) { tuya::send_dp(dp, tuya::DP_VALUE, math_round(v * 100), #{ seq: 1 }) }

// me201wzLevel: the result of the message, given by the first of its level datapoints
fn me201wz_level(own_dp, meta) {
    let dp = #{};
    let first = ();
    for entry in meta.msg.data.dpValues {
        if entry.dp in [1, 2, 22, 114] {
            if first == () { first = entry.dp; }
            dp[js_string(entry.dp)] = tuya::dp_value(entry);
        }
    }
    if first != own_dp { return (); }
    let result = #{};
    if dp["1"] != () {
        result.liquid_state = switch dp["1"] {
            0 => "normal", 1 => "low", 2 => "high",
            _ => throw `Value '${js_string(dp["1"])}' is not allowed, expected one of 1,0,2`,
        };
    }
    let depth = if dp["2"] != () { dp["2"] } else { dp["114"] };
    if depth != () { result.liquid_depth = depth / 100.0; }
    if meta.device.manufacturer_name == "_TZE284_mxujdmxo" {
        // The ME202WZ never reports the percentage: it is the depth, relative to liquid_depth_max
        let depth_max = meta.state.liquid_depth_max;
        if result.liquid_depth != () && js_truthy(depth_max) {
            let percent = math_round(result.liquid_depth / depth_max * 100);
            result.liquid_level_percent = if percent < 0 { 0 } else if percent > 100 { 100 } else { percent };
        }
    } else if dp["22"] != () {
        result.liquid_level_percent = dp["22"];
    }
    me201wz_filter_glitches(result, meta)
}

// The depth is impossible, or (with the filter_level_jumps option) jumps more than 5 cm and
// hasn't been read steadily for 12 hours
fn me201wz_is_glitch(result, meta) {
    let state = meta.state;
    let filter_jumps = meta.options.filter_level_jumps == true;
    let depth = result.liquid_depth;
    let last_depth = state.liquid_depth;
    if depth == () {
        let percent = result.liquid_level_percent;
        let depth_max = state.liquid_depth_max;
        if !filter_jumps || percent == () || last_depth == () || !js_truthy(depth_max) { return false; }
        let expected = last_depth * 1.0 / depth_max * 100;
        if expected > 100 { expected = 100; }
        return (percent * 1.0 - expected).abs() > 5.0 / depth_max;
    }
    let has_height = meta.device.manufacturer_name in ["_TZE284_kyyu8rbj", "_TZE2841000000_kyyu8rbj", "_TZE2841000000_7uqwvoua"];
    if depth < 0 || (has_height && state.installation_height != () && depth > state.installation_height) { return true; }
    if filter_jumps && last_depth != () && (depth - last_depth).abs() > 0.05 {
        let candidate = store_get(meta, "me201wzCandidate");
        if candidate == () || (depth - candidate.depth).abs() > 0.03 {
            store_put(meta, "me201wzCandidate", #{ depth: depth, since: date_now() });
            return true;
        }
        if date_now() - candidate.since < 12 * 60 * 60 * 1000 { return true; }
    }
    store_clear(meta, "me201wzCandidate");
    false
}

// me201wzFilterGlitches
fn me201wz_filter_glitches(result, meta) {
    if me201wz_is_glitch(result, meta) { return #{}; }
    // Hold back a liquid state that doesn't match the level, publish it once an accepted level
    // matches it.
    let state = meta.state;
    let percent = result.liquid_level_percent;
    let level = if percent != () { percent } else { state.liquid_level_percent };
    if state.min_set == () || state.max_set == () || level == () { return result; }
    let matches = |s| (s == "low" && level <= state.min_set + 1)
        || (s == "high" && level >= state.max_set - 1)
        || (s == "normal" && level >= state.min_set - 1 && level <= state.max_set + 1);
    if result.liquid_state != () && !matches.call(result.liquid_state) {
        store_put(meta, "me201wzPendingState", result.liquid_state);
        result.remove("liquid_state");
    } else if result.liquid_state == () && percent != () {
        let pending = store_get(meta, "me201wzPendingState");
        if pending != () && pending != state.liquid_state && matches.call(pending) { result.liquid_state = pending; }
    }
    if result.liquid_state != () { store_clear(meta, "me201wzPendingState"); }
    result
}
