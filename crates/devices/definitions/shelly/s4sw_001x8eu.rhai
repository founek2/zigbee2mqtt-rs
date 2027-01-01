// Shelly S4SW-001X8EU — 1 Mini Gen 4 (white label: S4SW-001X16EU 1 Gen 4)
// Port of the zigbee-herdsman-converters definition (src/devices/shelly.ts).
// The switch input is named sw1 (endpoint 2) only when the device has it (it exists when an
// input is wired); input events, the input type (set over RPC) and the input mode are native.

device(#{
    zigbee_model: ["Mini1", "1 Mini"],
    fingerprint: [#{ model_id: "1", manufacturer_name: "Shelly" }],
    model: "S4SW-001X8EU",
    vendor: "Shelly",
    description: "1 Mini Gen 4",
    version: "0.0.1",
    white_label: [
        #{ vendor: "Shelly", model: "S4SW-001X16EU", description: "1 Gen 4", fingerprint: [#{ model_id: "1", manufacturer_name: "Shelly" }] },
    ],
    ota: true,
    from_zigbee: [
        shelly::fz_one_switch_input_events(),
        shelly::fz_one_switch_input_scene_events(),
        shelly::fz_switch_input_type(),
    ],
    to_zigbee: [shelly::tz_switch_input_type()],
    device_exposes: [
        e::action(["input_1_on", "input_1_off", "input_1_toggle", "input_1_single", "input_1_double", "input_1_triple", "input_1_hold"]),
    ] + shelly::switch_input_exposes(#{ sw1: 2 }),
    extend: [
        shelly::device_endpoints(#{ sw1: 2 }),
        on_off(#{ power_on_behavior: false }),
        shelly::custom_clusters(),
        shelly::rpc_setup(["1PMInputMode"]),
        shelly::wifi_setup(),
        identify(),
    ],
    configure: [
        zcl::for_endpoints([2], [
            zcl::bind("genOnOff"),
            zcl::bind("genScenes"),
            zcl::read("genOnOffSwitchCfg", ["switchType"]),
        ]),
    ],
});
