// Custom clusters and local converters of herdsman's src/devices/terncy.ts that several
// definitions share. Scripts use them with `import "local";` as `local::aduro_smart_cluster()`.

const XIAOYAN_MANUFACTURER_CODE = 0x1228;
const ADURO_SMART_CLUSTER = "manuSpecificClusterAduroSmart";
const DIMMER_POWER_CLUSTER = "terncyDimmerPower";
const DIMMER_LIGHT_EFFECT_CLUSTER = "terncyDimmerLightEffect";
const CLICK_ACTIONS = ["single", "double", "triple", "quadruple", "5_click", "6_click", "7_click"];
const WIRELESS_LED_STATUS = [["off", 0], ["on", 1]];
const LED_FEEDBACK_MODE = [["positive", 0], ["negative", 1]];
const OPERATION_MODE = [["control_relay", 0], ["wireless", 1]];
const LIGHT_UP_CURVE = [["fast_start", 0], ["uniform", 1], ["slow_start", 2]];

// terncyExtend.addClusterAduroSmart()
fn aduro_smart_cluster() {
    let command = |id, type| #{ id: id, parameters: [#{ name: "value", type: type }] };
    custom_cluster(global::ADURO_SMART_CLUSTER, 0xfccc, #{
        terncyRotation: #{ id: 0x001b, type: "uint16" },
        cfgSwPureInput: #{ id: 0x001c, type: "bool" },
        cfgButtonLedPolarity: #{ id: 0x001f, type: "uint8", write: true },
        cfgButtonLedStatus: #{ id: 0x0020, type: "uint8" },
        cfgDisabledRelayStatus: #{ id: 0x0021, type: "uint8" },
        cfgSelfBindingId: #{ id: 0x0025, type: "uint8", write: true },
        cfgLoopHasRelay: #{ id: 0x0026, type: "bool" },
    }, #{
        manufacturer_code: global::XIAOYAN_MANUFACTURER_CODE,
        commands: #{
            cmd0: #{ id: 0x00, parameters: [] },
            enableRelay: command.call(0x13, "uint8"),
            configIndicatorLed: command.call(0x16, "bool"),
            setInputMode: command.call(0x1c, "uint8"),
            enablePureInput: command.call(0x1d, "uint8"),
            setSwitchPolarity: command.call(0x1e, "uint8"),
            setButtonLedStatus: command.call(0x1f, "uint8"),
        },
    })
}

// terncyExtend.addDimmerPowerCluster()
fn dimmer_power_cluster() {
    custom_cluster(global::DIMMER_POWER_CLUSTER, 0xfccc, #{}, #{
        manufacturer_code: global::XIAOYAN_MANUFACTURER_CODE,
        commands: #{
            powerCalibration: #{ id: 0x08, parameters: [
                #{ name: "mode", type: "uint8" },
                #{ name: "current", type: "uint32" },
                #{ name: "reserved", type: "uint32" },
            ] },
        },
    })
}

// terncyExtend.addDimmerLightEffectCluster()
fn dimmer_light_effect_cluster() {
    custom_cluster(global::DIMMER_LIGHT_EFFECT_CLUSTER, 0xfccd, #{
        xyPwmLowFrequency: #{ id: 0x0002, type: "uint16" },
        xyRevertColorTempGpio: #{ id: 0x0005, type: "bool", write: true },
        xyLightUpCurve: #{ id: 0x0007, type: "uint8", write: true },
        mappedXyLevel: #{ id: 0x0009, type: "uint16" },
    }, #{
        manufacturer_code: global::XIAOYAN_MANUFACTURER_CODE,
        commands: #{
            adjustStartLevel: #{ id: 0x00, parameters: [#{ name: "level", type: "uint32" }] },
            setColorTempRange: #{ id: 0x03, parameters: [
                #{ name: "min", type: "uint16" },
                #{ name: "max", type: "uint16" },
            ] },
            setBezier: #{ id: 0x05, parameters: [
                #{ name: "type", type: "uint8" },
                #{ name: "x1", type: "uint16" },
                #{ name: "y1", type: "uint16" },
                #{ name: "x2", type: "uint16" },
                #{ name: "y2", type: "uint16" },
                #{ name: "x3", type: "uint16" },
                #{ name: "y3", type: "uint16" },
            ] },
        },
    })
}

// lookupNumber(value, key, lookup): `[name, value]` of `String(value)`, else herdsman's error.
fn lookup_number(value, key, lookup) {
    let name = if type_of(value) == "string" { value } else { js_string(value) };
    for entry in lookup {
        if entry[0] == name {
            return entry;
        }
    }
    throw `${key} must be one of: ${lookup.map(|e| e[0]).reduce(|s, n| if s == () { n } else { s + ", " + n })}`;
}

// numberInRange(value, key, min, max)
fn number_in_range(value, key, min, max) {
    let number = js_number(value);
    if number.is_nan || number.is_infinite || number < min || number > max {
        throw `${key} must be a number from ${min} to ${max}`;
    }
    math_round(number)
}

// stateNumber(meta, key, fallback)
fn state_number(meta, key, fallback) {
    // a missing key is `()`, herdsman's undefined (NaN), not null (0)
    if meta.state[key] == () {
        return fallback;
    }
    let value = js_number(meta.state[key]);
    if value.is_nan || value.is_infinite { fallback } else { value }
}

// booleanValue(value, key)
fn boolean_value(value, key) {
    if type_of(value) == "bool" {
        return value;
    }
    let normalized = (if type_of(value) == "string" { value } else { js_string(value) }).to_lower();
    if normalized in ["true", "on", "1"] {
        return true;
    }
    if normalized in ["false", "off", "0"] {
        return false;
    }
    throw `${key} must be true or false`;
}

// The actions of ws01Exposes / ws07EndpointActions for `endpoints`.
fn endpoint_actions(endpoints) {
    let actions = [];
    for ep in endpoints {
        for a in global::CLICK_ACTIONS + ["hold", "release"] {
            actions.push(`${a}_${ep[0]}`);
        }
    }
    actions
}

// fzLocal.ws01_action (`checked`: data length checks) and fzLocal.ws07_action
fn fz_action(endpoints, checked) {
    #{ cluster: global::ADURO_SMART_CLUSTER, types: ["raw"],
       convert: |msg, meta| {
           let data = msg.data.raw;
           let ep = get_key(endpoints, msg.endpoint);
           if ep == () || data.byte(0) != 0x0d || data.byte(1) != 0x28 || data.byte(2) != 0x12 {
               return ();
           }
           if data.byte(4) == 0x00 && (!checked || data.len() >= 7) {
               let click = data.byte(6);
               if click >= 1 && click <= 7 {
                   return #{ action: `${global::CLICK_ACTIONS[click - 1]}_${ep}` };
               }
           }
           if data.byte(4) == 0x29 && (!checked || data.len() >= 9) && (data.byte(5) == 0x02 || data.byte(5) == 0x08) {
               // `data[7] + (data[8] << 8)` is NaN on a short ws07 frame
               let duration = if data.len() >= 9 { data.byte(7) + (data.byte(8) << 8) } else { () };
               return #{
                   action: `${if data.byte(5) == 0x02 { "hold" } else { "release" }}_${ep}`,
                   action_duration: duration,
               };
           }
       } }
}

// fzLocal.ws01_switch_config
fn fz_ws01_switch_config(endpoints) {
    #{ cluster: global::ADURO_SMART_CLUSTER, types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let ep = get_key(endpoints, msg.endpoint);
           if ep == () {
               return ();
           }
           let state = #{};
           if type_of(msg.data.cfgSwPureInput) == "bool" {
               state[`operation_mode_${ep}`] = if msg.data.cfgSwPureInput { "wireless" } else { "control_relay" };
           }
           let led_status = get_key(global::WIRELESS_LED_STATUS, msg.data.cfgButtonLedStatus);
           if led_status != () {
               state[`wireless_led_status_${ep}`] = led_status;
           }
           let feedback_mode = get_key(global::LED_FEEDBACK_MODE, msg.data.cfgButtonLedPolarity);
           if feedback_mode != () {
               state[`led_feedback_mode_${ep}`] = feedback_mode;
           }
           if state.is_empty() { () } else { state }
       } }
}

// sendWs01SwitchConfig / sendWs07SwitchConfig
fn switch_config(command, value) {
    zcl::command(global::ADURO_SMART_CLUSTER, command, #{ value: value },
        #{ manufacturer_code: global::XIAOYAN_MANUFACTURER_CODE })
}

// tzLocal.ws01_* / tzLocal.ws07_*: operation_mode, wireless_led_status, led_feedback_mode
fn tz_switch_config() {
    [
        #{ key: ["operation_mode"], convert_set: |key, value, meta| {
            let mode = lookup_number(value, key, global::OPERATION_MODE);
            #{ actions: [switch_config("enablePureInput", mode[1])], state: #{ operation_mode: mode[0] } }
        } },
        #{ key: ["wireless_led_status"], convert_set: |key, value, meta| {
            let status = lookup_number(value, key, global::WIRELESS_LED_STATUS);
            #{ actions: [switch_config("setButtonLedStatus", status[1])], state: #{ wireless_led_status: status[0] } }
        } },
        #{ key: ["led_feedback_mode"], convert_set: |key, value, meta| {
            let mode = lookup_number(value, key, global::LED_FEEDBACK_MODE);
            let write = zcl::write(global::ADURO_SMART_CLUSTER, "cfgButtonLedPolarity", "uint8", mode[1],
                #{ manufacturer_code: global::XIAOYAN_MANUFACTURER_CODE, src_endpoint: 110 });
            #{ actions: [write], state: #{ led_feedback_mode: mode[0] } }
        } },
    ]
}

// The configuration exposes of ws01Exposes for each of `endpoints`, grouped by expose as in
// TERNCY-WS07-D3 (`grouped`) or by endpoint as in ws01Exposes.
fn switch_config_exposes(endpoints, grouped) {
    let operation_mode = |ep| e::enum_("operation_mode", access::STATE_SET, ["control_relay", "wireless"])
        .with_endpoint(ep).with_description("Control relay or act as wireless switch").with_category("config");
    let led_status = |ep| e::enum_("wireless_led_status", access::STATE_SET, ["off", "on"])
        .with_endpoint(ep).with_description("LED state while in wireless switch mode").with_category("config");
    let feedback = |ep| e::enum_("led_feedback_mode", access::STATE_SET, ["positive", "negative"])
        .with_endpoint(ep).with_description("Relay-mode LED feedback relation").with_category("config");
    let exposes = [];
    if grouped {
        for f in [operation_mode, led_status, feedback] {
            for ep in endpoints {
                exposes.push(f.call(ep[0]));
            }
        }
    } else {
        for ep in endpoints {
            exposes += [operation_mode.call(ep[0]), led_status.call(ep[0]), feedback.call(ep[0])];
        }
    }
    exposes
}

// ws01Exposes(relayCount)
fn ws01_exposes(relay_count) {
    let all = [["l1", 1], ["l2", 2], ["l3", 3], ["l4", 4]];
    let exposes = switch_config_exposes(all.extract(0, relay_count), false);
    exposes += [e::action(endpoint_actions(all)), action_duration()];
    exposes
}

// The exposes of TERNCY-WS07-D3
fn ws07_exposes() {
    let endpoints = [["l1", 1], ["l2", 2], ["l3", 3]];
    let exposes = switch_config_exposes(endpoints, true);
    exposes += [e::action(endpoint_actions(endpoints)), action_duration()];
    exposes
}

// fzLocal.terncy_knob
fn fz_knob() {
    #{ cluster: global::ADURO_SMART_CLUSTER, types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let rotation = msg.data.terncyRotation;
           if is_number(rotation) {
               let direction = if rotation > 0 { "clockwise" } else { "counterclockwise" };
               return #{ action: "rotate", action_direction: direction, action_number: abs(rotation) / 12.0 };
           }
       } }
}

// The side of a motion frame of fzLocal.terncy_raw, or `()`.
fn motion_side(data) {
    if data.byte(4) != 4 {
        return ();
    }
    switch data.byte(7) { 5 | 7 => "right", 40 | 56 => "left" }
}

// herdsman's `{...msg, type: "attributeReport", data: {occupancy: 1}}` of fzLocal.terncy_raw
const OCCUPANCY = #{ type: "attributeReport", data: #{ occupancy: 1 } };

// fzLocal.terncy_raw: clicks, and motion through fz.occupancy_with_timeout (its timers in the
// responder)
fn terncy_raw() {
    extend(#{
        from_zigbee: [#{ cluster: global::ADURO_SMART_CLUSTER, types: ["raw"],
            convert: |msg, meta| {
                let data = msg.data.raw;
                if data.byte(4) == 0 {
                    let value = data.byte(6);
                    if value >= 1 && value <= 4 {
                        return #{ action: ["single", "double", "triple", "quadruple"][value - 1] };
                    }
                    return ();
                }
                let side = motion_side(data);
                if side != () {
                    let payload = fz::occupancy_with_timeout().convert(global::OCCUPANCY, meta);
                    if payload != () {
                        payload.action_side = side;
                        payload.side = side;
                    }
                    return payload;
                }
            } }],
        responders: [#{ cluster: global::ADURO_SMART_CLUSTER, types: ["raw"],
            respond: |msg, meta| {
                if motion_side(msg.data.raw) == () { [] }
                else { fz::occupancy_with_timeout().respond(global::OCCUPANCY, meta) }
            } }],
    })
}

// fzLocal.terncy_pp01_motion: the illuminance (uint16 LE) and the PIR bitmap of a motion message,
// interrupt / detection bits 0x04 / 0x01 for the right sensor, 0x20 / 0x08 for the left one;
// each side's occupancy clears after `occupancy_timeout` seconds (default 90, 0: never)
const PP01_SIDES = [["occupancy_right", 0x04, 0x01], ["occupancy_left", 0x20, 0x08]];

fn pp01_motion_bits(data) {
    if data.len() < 8 || data.byte(4) != 4 { () } else { data.byte(7) }
}

fn pp01_timeout(meta) {
    let t = meta.options.occupancy_timeout;
    if t == () { 90.0 } else { to_number(t) }
}

fn terncy_pp01_motion() {
    extend(#{
        from_zigbee: [#{ cluster: global::ADURO_SMART_CLUSTER, types: ["raw"],
            convert: |msg, meta| {
                let data = msg.data.raw;
                let bits = pp01_motion_bits(data);
                if bits == () {
                    return ();
                }
                let payload = #{ illuminance: data.byte(5) | (data.byte(6) << 8) };
                for side in global::PP01_SIDES {
                    if (bits & side[1]) != 0 {
                        payload[side[0]] = (bits & side[2]) != 0;
                    }
                }
                payload
            } }],
        responders: [#{ cluster: global::ADURO_SMART_CLUSTER, types: ["raw"],
            respond: |msg, meta| {
                let bits = pp01_motion_bits(msg.data.raw);
                let actions = [];
                if bits == () {
                    return actions;
                }
                let timeout = pp01_timeout(meta);
                for side in global::PP01_SIDES {
                    if (bits & side[1]) == 0 {
                        continue;
                    }
                    let key = `${side[0]}_timer_${msg.endpoint}`;
                    actions.push(zcl::cancel_timers(key));
                    if (bits & side[2]) != 0 && timeout != 0 {
                        let state = #{};
                        state[side[0]] = false;
                        actions.push(zcl::timer(key, (timeout * 1000).round().to_int(), zcl::publish_state(state)));
                    }
                }
                actions
            } }],
    })
}

// fzLocal.dim003_light_effect_attributes
fn fz_dim003_light_effect() {
    #{ cluster: global::DIMMER_LIGHT_EFFECT_CLUSTER, types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let curve = get_key(global::LIGHT_UP_CURVE, msg.data.xyLightUpCurve);
           if curve != () { #{ light_up_curve: curve } }
       } }
}

fn xiaoyan() {
    #{ manufacturer_code: global::XIAOYAN_MANUFACTURER_CODE }
}

// tzLocal.dim003_*
fn tz_dim003() {
    [
        #{ key: ["rated_max_current_ma"], convert_set: |key, value, meta| {
            let current = number_in_range(value, key, 120, 4950);
            let command = zcl::command(global::DIMMER_POWER_CLUSTER, "powerCalibration",
                #{ mode: 0, current: current, reserved: 0 }, xiaoyan());
            #{ actions: [command], state: #{ rated_max_current_ma: current } }
        } },
        #{ key: ["startup_depth_calibration"], convert_set: |key, value, meta| {
            let level = number_in_range(value, key, 0, 5000);
            let command = zcl::command(global::DIMMER_LIGHT_EFFECT_CLUSTER, "adjustStartLevel", #{ level: level }, xiaoyan());
            #{ actions: [command], state: #{ startup_depth_calibration: level } }
        } },
        #{ key: ["color_temperature_range_min_kelvin", "color_temperature_range_max_kelvin"], convert_set: |key, value, meta| {
            let next = number_in_range(value, key, 1000, 10000);
            let min = if key == "color_temperature_range_min_kelvin" { next }
                else { state_number(meta, "color_temperature_range_min_kelvin", 1600) };
            let max = if key == "color_temperature_range_max_kelvin" { next }
                else { state_number(meta, "color_temperature_range_max_kelvin", 7000) };
            if min >= max {
                throw "color_temperature_range_min_kelvin must be lower than color_temperature_range_max_kelvin";
            }
            let command = zcl::command(global::DIMMER_LIGHT_EFFECT_CLUSTER, "setColorTempRange",
                #{ min: math_round(1000000.0 / max), max: math_round(1000000.0 / min) }, xiaoyan());
            #{ actions: [command], state: #{ color_temperature_range_min_kelvin: min, color_temperature_range_max_kelvin: max } }
        } },
        #{ key: ["color_temperature_io_reversed"], convert_set: |key, value, meta| {
            let reversed = boolean_value(value, key);
            let write = zcl::write(global::DIMMER_LIGHT_EFFECT_CLUSTER, "xyRevertColorTempGpio", "bool", reversed, xiaoyan());
            #{ actions: [write], state: #{ color_temperature_io_reversed: reversed } }
        } },
        #{ key: ["light_up_curve"], convert_set: |key, value, meta| {
            let curve = lookup_number(value, key, global::LIGHT_UP_CURVE);
            let write = zcl::write(global::DIMMER_LIGHT_EFFECT_CLUSTER, "xyLightUpCurve", "uint8", curve[1], xiaoyan());
            #{ actions: [write], state: #{ light_up_curve: curve[0] } }
        } },
    ]
}

// e.action_duration()
fn action_duration() {
    e::numeric("action_duration", access::STATE).with_unit("s")
        .with_description("Triggered action duration in seconds").with_category("diagnostic")
}
