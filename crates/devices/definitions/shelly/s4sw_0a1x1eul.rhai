// Shelly S4SW-0A1X1EUL — 1L Gen4
// Port of the zigbee-herdsman-converters definition (src/devices/shelly.ts).
// The relay is endpoint 1 (unnamed, so `state` has no suffix); the switch inputs are named sw1
// (endpoint 2) and sw2 (endpoint 3) when the device has them. Input events, the input type
// (set over RPC) and momentary toggle binding are native Shelly converters.

fn momentary_toggle_binding(endpoint) {
    e::binary("momentary_toggle_binding", access::ALL, "ON", "OFF")
        .with_endpoint(endpoint)
        .with_description("Enable or disable toggle commands for a direct group binding with a momentary input")
}

device(#{
    zigbee_model: ["1L"],
    model: "S4SW-0A1X1EUL",
    vendor: "Shelly",
    description: "1L Gen4",
    version: "0.0.1",
    ota: true,
    from_zigbee: [
        shelly::fz_switch_inputs_events(),
        shelly::fz_switch_inputs_scene_events(),
        shelly::fz_momentary_toggle_binding(),
        shelly::fz_switch_input_type(),
    ],
    to_zigbee: [shelly::tz_momentary_toggle_binding(), shelly::tz_switch_input_type()],
    device_exposes: [
        e::action([
            "input_1_on", "input_1_off", "input_1_toggle", "input_1_single", "input_1_double", "input_1_triple", "input_1_hold",
            "input_2_on", "input_2_off", "input_2_toggle", "input_2_single", "input_2_double", "input_2_triple", "input_2_hold",
        ]),
    ] + shelly::switch_input_exposes(#{ sw1: 2, sw2: 3 }) + [
        momentary_toggle_binding("sw1"),
        momentary_toggle_binding("sw2"),
    ],
    extend: [
        shelly::device_endpoints(#{ sw1: 2, sw2: 3 }),
        on_off(#{ power_on_behavior: false }),
        shelly::custom_clusters(),
        shelly::rpc_setup(["1LInputMode"]),
        shelly::wifi_setup(),
        identify(),
    ],
    configure: [
        zcl::for_endpoints([2, 3], [
            zcl::bind("genOnOff"),
            zcl::bind("genScenes"),
            zcl::read("genOnOffSwitchCfg", ["switchActions"]),
        ]),
    ],
});
