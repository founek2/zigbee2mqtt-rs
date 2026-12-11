// Tuya ERS-10TZBVK-AA — Smart knob
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ERS-10TZBVK-AA").

device(#{
    fingerprint: [
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_4fjiwweb" },
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_uri7ongn" },
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_ixla93vd" },
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_qja6nq5z" },
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_ugi8ky6u" },
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_1fqpj6qz" },
    ],
    model: "ERS-10TZBVK-AA",
    vendor: "Tuya",
    description: "Smart knob",
    white_label: [
        #{ vendor: "Moes", model: "SYT-ZB01", description: "Smart knob", fingerprint: [#{ manufacturer_name: "_TZ3000_1fqpj6qz" }] },
        #{ vendor: "Immax", model: "07768L", description: "NEO Smart rotary knob", fingerprint: [#{ manufacturer_name: "_TZ3000_ugi8ky6u" }] },
    ],

    exposes: [
        e::action(["toggle", "brightness_step_up", "brightness_step_down", "color_temperature_step_up", "color_temperature_step_down", "saturation_move", "hue_move", "hue_stop", "single", "double", "hold", "rotate_left", "rotate_right"]),
        e::numeric("action_brightness_delta", access::STATE).with_value_min(-255).with_value_max(255),
        e::numeric("action_step_size", access::STATE).with_value_min(0).with_value_max(255),
        e::numeric("action_color_temperature_delta", access::STATE).with_value_min(-65535).with_value_max(65535),
        e::numeric("action_transition_time", access::STATE).with_unit("s"),
        e::numeric("action_rate", access::STATE).with_value_min(0).with_value_max(255),
        e::battery(),
        e::enum_("operation_mode", access::ALL, ["command", "event"]).with_description("Operation mode: \"command\" - for group control, \"event\" - for clicks"),
    ],

    from_zigbee: [fz::command_step(), fz::command_toggle(), fz::command_move_hue(), fz::command_step_color_temperature(), #{ cluster: "lightingColorCtrl", types: ["raw"], convert: |msg, meta| { let b = msg.data.raw; if b.len() < 3 || b[2] != 71 { return (); } if already_processed(msg, meta) { return (); } let payload = #{ action: postfix_with_endpoint_name("hue_stop", msg, meta) }; add_action_group(payload, msg); payload } }, tuya::fz_multi_action(), tuya::fz_operation_mode(), fz::battery()],
    to_zigbee: [tuya::tz_operation_mode()],

    extend: [
        tuya::base(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::optional(zcl::write("genOnOff", "tuyaOperationMode", "enum8", 1, #{ endpoint: 1 })),
        zcl::read("genOnOff", ["tuyaOperationMode"], #{ endpoint: 1 }),
        zcl::optional(zcl::read("manuSpecificTuya3", [0xd011], #{ endpoint: 1 })),
        zcl::read("genPowerCfg", ["batteryVoltage", "batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
