// Shelly S4SN-0A24X — i4 Gen4
// Port of the zigbee-herdsman-converters definition (src/devices/shelly.ts).
// Four detached inputs sw1-sw4 on endpoints 1-4 (no relay): they report actions and, with
// momentary toggle binding, can drive a directly bound group. Input events, the input type
// (set over RPC) and momentary toggle binding are native Shelly converters.

fn momentary_toggle_binding(endpoint, id) {
    e::if_endpoints(
        e::binary("momentary_toggle_binding", access::ALL, "ON", "OFF")
            .with_endpoint(endpoint)
            .with_description("Enable or disable toggle commands for a direct group binding with a momentary input")
            .with_category("config"),
        [id],
    )
}

fn input_actions() {
    let actions = [];
    for input in [1, 2, 3, 4] {
        for event in ["on", "off", "toggle", "single", "double", "triple", "hold"] {
            actions.push(`input_${input}_${event}`);
        }
    }
    actions
}

device(#{
    zigbee_model: ["I4"],
    model: "S4SN-0A24X",
    vendor: "Shelly",
    description: "i4 Gen4",
    ota: true,
    from_zigbee: [
        shelly::fz_switch_inputs_events(),
        shelly::fz_switch_inputs_scene_events(),
        shelly::fz_momentary_toggle_binding(),
        shelly::fz_switch_input_type(),
    ],
    to_zigbee: [shelly::tz_momentary_toggle_binding(), shelly::tz_switch_input_type()],
    device_exposes: [e::action(input_actions())]
        + shelly::switch_input_exposes(#{ sw1: 1, sw2: 2, sw3: 3, sw4: 4 })
        + [
            momentary_toggle_binding("sw1", 1),
            momentary_toggle_binding("sw2", 2),
            momentary_toggle_binding("sw3", 3),
            momentary_toggle_binding("sw4", 4),
        ],
    extend: [
        shelly::device_endpoints(#{ sw1: 1, sw2: 2, sw3: 3, sw4: 4 }),
        shelly::custom_clusters(),
        shelly::wifi_setup(),
        identify(),
    ],
    configure: [
        zcl::for_endpoints([1, 2, 3, 4], [
            zcl::bind("genOnOff"),
            zcl::bind("genScenes"),
            zcl::read("genOnOffSwitchCfg", ["switchType", "switchActions"]),
        ]),
    ],
});
