// Extends of herdsman-converters' lib/sunricher.ts that scripts share, with `import "local";`.

// sunricher.extend.configureReadModelID(): a module whose device type is switched (curtain or
// light) reports another modelId; the configure reads it and interviews the device again, so
// the definition follows (https://github.com/Koenkk/zigbee-herdsman-converters/issues/3016).
// The model is taken before the read, which changes it (herdsman `updateGenBasic`).
fn configure_read_model_id() {
    extend(#{ configure: [zcl::computed(|meta| {
        let old_model = meta.device.model_id;
        let endpoint = meta.device.endpoints[0].id;
        [zcl::read_then(zcl::read("genBasic", ["modelId"], #{ endpoint: endpoint }), |values, meta| {
            let new_model = values.modelId;
            if old_model != new_model {
                log_info(`Detected Sunricher device mode change, from '${old_model}' to '${new_model}'. Triggering re-interview.`);
                return [zcl::interview()];
            }
            []
        })]
    })] })
}

// The Pro remotes and panels: what they send on the manufacturer cluster 0xff03 (a raw frame:
// byte 3 is the message type, 4 to 6 its data), bound to the coordinator by the configure.
const REMOTE_CLUSTER = "65283";
const PRESS_TYPES = #{ "1": "short_press", "2": "double_press", "3": "hold", "4": "hold_released" };
const DIRECTIONS = #{ "1": "clockwise", "2": "anti_clockwise" };

fn lookup_or(table, key, fallback) {
    let value = table.get(`${key}`);
    if value == () { fallback } else { value }
}

// The buttons whose bit is set in `mask` (bit 0: button 1), each named by `name(button)`.
fn pressed_buttons(mask, count, name) {
    let buttons = [];
    for i in 0..count {
        if ((mask >> i) & 1) == 1 {
            buttons.push(name.call(i + 1));
        }
    }
    buttons
}

fn remote_extend(actions, convert) {
    extend(#{
        from_zigbee: [#{ cluster: global::REMOTE_CLUSTER, types: ["raw"], convert: convert }],
        exposes: [e::action(actions)],
        configure: [zcl::bind(global::REMOTE_CLUSTER, #{ endpoint: 1 })],
    })
}

// sunricher.extend.SRZG9002KR12Pro()
fn srzg9002kr12pro() {
    remote_extend(["short_press", "double_press", "hold", "hold_released", "clockwise_rotation", "anti_clockwise_rotation"],
        |msg, meta| {
            let bytes = msg.data.raw;
            let message_type = bytes.byte(3);
            if message_type == 0x01 {
                let action = lookup_or(global::PRESS_TYPES, bytes.byte(6), "unknown");
                let mask = (bytes.byte(4) << 8) | bytes.byte(5);
                let special = #{ "9": "knob", "11": "k9", "12": "k10", "15": "k11", "16": "k12" };
                let buttons = pressed_buttons(mask, 16, |button| lookup_or(special, button, `k${button}`));
                return #{ action: action, action_buttons: buttons };
            }
            if message_type == 0x03 {
                let direction = lookup_or(global::DIRECTIONS, bytes.byte(4), "unknown");
                return #{ action: `${direction}_rotation`, action_speed: bytes.byte(6) };
            }
            #{ action: "unknown" }
        })
}

// sunricher.extend.SRZG2836D5Pro()
fn srzg2836d5pro() {
    remote_extend(["short_press", "double_press", "hold", "hold_released", "clockwise_rotation", "anti_clockwise_rotation", "stop_rotation"],
        |msg, meta| {
            let bytes = msg.data.raw;
            let message_type = bytes.byte(3);
            if message_type == 0x01 {
                let action = lookup_or(global::PRESS_TYPES, bytes.byte(6), "unknown");
                let names = #{ "1": "top_left", "2": "top_right", "3": "bottom_left", "4": "bottom_right", "5": "center" };
                let buttons = pressed_buttons(bytes.byte(5), 5, |button| lookup_or(names, button, `unknown_${button}`));
                return #{ action: action, action_buttons: buttons };
            }
            if message_type == 0x03 {
                let direction = if bytes.byte(5) == 0x02 { "stop" } else { lookup_or(global::DIRECTIONS, bytes.byte(4), "unknown") };
                return #{ action: `${direction}_rotation`, action_speed: bytes.byte(6) };
            }
            #{ action: "unknown" }
        })
}

// sunricher.extend.SRZG9002K16Pro(): the buttons are numbered by column (button 2 is k5)
fn srzg9002k16pro() {
    remote_extend(["short_press", "double_press", "hold", "hold_released"],
        |msg, meta| {
            let bytes = msg.data.raw;
            if bytes.byte(3) == 0x01 {
                let action = lookup_or(global::PRESS_TYPES, bytes.byte(6), "unknown");
                let mask = (bytes.byte(4) << 8) | bytes.byte(5);
                let buttons = pressed_buttons(mask, 16, |button| {
                    let row = (button - 1) / 4;
                    let col = (button - 1) % 4;
                    `k${col * 4 + row + 1}`
                });
                return #{ action: action, action_buttons: buttons };
            }
            #{ action: "unknown" }
        })
}

// sunricher.extend.SRZG2856Pro(): the presses come as the custom cluster's `press` command
fn srzg2856pro() {
    extend(#{
        from_zigbee: [#{ cluster: "sunricherRemote", types: ["commandPress"], convert: |msg, meta| {
            if msg.data.messageType == 0x01 {
                let action = lookup_or(global::PRESS_TYPES, msg.data.pressType, "unknown");
                let mask = (msg.data.button2 << 8) | msg.data.button1;
                let buttons = pressed_buttons(mask, 16, |button| `k${button}`);
                return #{ action: action, action_buttons: buttons };
            }
            #{ action: "unknown" }
        } }],
        exposes: [e::action(["short_press", "double_press", "hold", "hold_released"])],
        configure: [zcl::bind("sunricherRemote", #{ endpoint: 1 })],
    })
}

// sunricher.extend.indicatorLight(): bit 0 of attribute 0xf001 of cluster 0xfc8b. herdsman
// looks the value up by its ID, but the definition's custom cluster (sunricherSensor) names the
// attribute (`indicatorLight`), so the value is never found: nothing is published, and a `/set`
// writes 1 or 0 after its read.
const SENSOR_CLUSTER = "64651";
const INDICATOR = 0xf001;
const INDICATOR_OPTIONS = #{ manufacturer_code: 0x120b };

fn indicator_light() {
    extend(#{
        exposes: [e::enum_("indicator_light", access::ALL, ["on", "off"]).with_description("Enable/disable the LED indicator").with_category("config")],
        from_zigbee: [#{ cluster: global::SENSOR_CLUSTER, types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            let value = msg.data.get(`${global::INDICATOR}`);
            if value == () { return (); }
            #{ indicator_light: if (value & 0x01) == 1 { "on" } else { "off" } }
        } }],
        to_zigbee: [#{ key: ["indicator_light"],
            convert_set: |key, value, meta| zcl::read_then(zcl::read(global::SENSOR_CLUSTER, [global::INDICATOR]), |values, meta| {
                let current = values.get(`${global::INDICATOR}`);
                let current = if current == () { 0 } else { current };
                let new_value = if value == "on" { current | 0x01 } else { current & -2 };
                #{ actions: [zcl::write(global::SENSOR_CLUSTER, global::INDICATOR, "uint8", new_value, global::INDICATOR_OPTIONS)],
                   state: #{ indicator_light: value } }
            }),
            convert_get: |key, meta| [zcl::read(global::SENSOR_CLUSTER, [global::INDICATOR], global::INDICATOR_OPTIONS)] }],
        configure: [
            zcl::bind(global::SENSOR_CLUSTER, #{ endpoint: 1 }),
            zcl::read(global::SENSOR_CLUSTER, [global::INDICATOR], global::INDICATOR_OPTIONS + #{ endpoint: 1 }),
        ],
    })
}

// sunricherModernExtend.zg2858A() (src/devices/sunricher.ts): the scene buttons write genBasic
// 0x4005 to the coordinator.
fn zg2858a() {
    extend(#{
        exposes: [e::enum_("action", access::STATE, ["scene_1", "scene_2", "scene_3", "scene_4", "scene_5", "scene_6"]).with_description("Triggered action (e.g. a button click)").with_category("diagnostic")],
        from_zigbee: [#{ cluster: "genBasic", types: ["write"], convert: |msg, meta| {
            let number = msg.data.get("16389");
            let payload = #{ action: postfix_with_endpoint_name(`scene_${if number == () { "undefined" } else { number }}`, msg, meta) };
            if already_processed(msg, meta) { return (); }
            add_action_group(payload, msg);
            payload
        } }],
        configure: [zcl::setup_binding("genBasic", #{ cluster_type: "output" })],
    })
}
