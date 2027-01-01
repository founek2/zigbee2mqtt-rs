// Shelly S4SW-002P16EU-SWITCH — 2PM Gen4 (Switch mode)
// Port of the zigbee-herdsman-converters definition (src/devices/shelly.ts).
// Relays l1 / l2 on endpoints 1 / 2 (state_l1, power_l1, ...), switch inputs sw1 / sw2 on
// endpoints 3 / 4 when the device has them. Input events, the input type and the input mode
// (both set over RPC) are native Shelly converters.

device(#{
    fingerprint: [
        #{
            type: "Router",
            manufacturer_name: "Shelly",
            model_id: "2PM",
            endpoints: [
                #{ id: 1, profile_id: 260, device_id: 266, input_clusters: [0, 3, 4, 5, 6, 2820, 1794], output_clusters: [] },
                #{ id: 2, profile_id: 260, device_id: 266, input_clusters: [4, 5, 6, 2820, 1794], output_clusters: [] },
                #{ id: 239, profile_id: 49153, device_id: 8193, input_clusters: [64513, 64514], output_clusters: [] },
                #{ id: 242, profile_id: 41440, device_id: 97, input_clusters: [], output_clusters: [33] },
            ],
        },
        #{
            type: "Router",
            manufacturer_name: "Shelly",
            model_id: "2PM",
            endpoints: [
                #{ id: 1, profile_id: 260, device_id: 266, input_clusters: [0, 3, 4, 5, 6, 2820, 1794], output_clusters: [25] },
                #{ id: 2, profile_id: 260, device_id: 266, input_clusters: [4, 5, 6, 2820, 1794], output_clusters: [] },
                #{ id: 3, input_clusters: [7], output_clusters: [3, 4, 5, 6] },
                #{ id: 4, input_clusters: [7], output_clusters: [3, 4, 5, 6] },
                #{ id: 5, input_clusters: [], output_clusters: [3, 4, 6, 8, 258] },
                #{ id: 239, profile_id: 49153, device_id: 8193, input_clusters: [64513, 64514], output_clusters: [] },
                #{ id: 242, profile_id: 41440, device_id: 97, input_clusters: [], output_clusters: [33] },
            ],
        },
    ],
    model: "S4SW-002P16EU-SWITCH",
    vendor: "Shelly",
    description: "2PM Gen4 (Switch mode)",
    version: "0.0.1",
    ota: true,
    from_zigbee: [
        shelly::fz_switch_inputs_events(),
        shelly::fz_switch_inputs_scene_events(),
        shelly::fz_switch_input_type(),
    ],
    to_zigbee: [shelly::tz_switch_input_type()],
    device_exposes: [
        e::action([
            "input_1_on", "input_1_off", "input_1_toggle", "input_1_single", "input_1_double", "input_1_triple", "input_1_hold",
            "input_2_on", "input_2_off", "input_2_toggle", "input_2_single", "input_2_double", "input_2_triple", "input_2_hold",
        ]),
    ] + shelly::switch_input_exposes(#{ sw1: 3, sw2: 4 }),
    extend: [
        shelly::device_endpoints([["l1", 1], ["l2", 2], ["sw1", 3], ["sw2", 4]]),
        on_off(#{ power_on_behavior: false, endpoint_names: ["l1", "l2"] }),
        electricity_meter(#{ produced_energy: true, ac_frequency: true, endpoint_names: ["l1", "l2"] }),
        shelly::custom_clusters(),
        shelly::rpc_setup(["2PMSwitchInputMode"]),
        shelly::wifi_setup(),
        identify(),
    ],
    configure: [
        zcl::for_endpoints([3, 4], [
            zcl::bind("genOnOff"),
            zcl::bind("genScenes"),
            zcl::read("genOnOffSwitchCfg", ["switchType"]),
        ]),
    ],
});
