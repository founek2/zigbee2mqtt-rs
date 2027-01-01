// Shelly S4SW-002P16EU-COVER — 2PM Gen4 (Cover mode)
// Port of the zigbee-herdsman-converters definition (src/devices/shelly.ts).
// The cover on endpoint 1 (tilt exposed unless slat control is off: `cover_tilt_enabled` option
// or the device's meta), switch inputs sw1 / sw2 on endpoints 2 / 3 when the device has them.
// herdsman's `CoverTiltAuto` RPC read is dormant (the firmware can't answer RPC reads).

device(#{
    fingerprint: [
        #{
            type: "Router",
            manufacturer_name: "Shelly",
            model_id: "2PM",
            endpoints: [
                #{ id: 1, profile_id: 260, device_id: 514, input_clusters: [0, 3, 4, 5, 258], output_clusters: [] },
                #{ id: 239, profile_id: 49153, device_id: 8193, input_clusters: [64513, 64514], output_clusters: [] },
                #{ id: 242, profile_id: 41440, device_id: 97, input_clusters: [], output_clusters: [33] },
            ],
        },
        #{
            type: "Router",
            manufacturer_name: "Shelly",
            model_id: "2PM",
            endpoints: [
                #{ id: 1, profile_id: 260, device_id: 514, input_clusters: [0, 3, 4, 5, 258], output_clusters: [25] },
                #{ id: 2, input_clusters: [7], output_clusters: [3, 4, 5, 6] },
                #{ id: 3, input_clusters: [7], output_clusters: [3, 4, 5, 6] },
                #{ id: 4, input_clusters: [], output_clusters: [3, 4, 6, 8, 258] },
                #{ id: 239, profile_id: 49153, device_id: 8193, input_clusters: [64513, 64514], output_clusters: [] },
                #{ id: 242, profile_id: 41440, device_id: 97, input_clusters: [], output_clusters: [33] },
            ],
        },
    ],
    model: "S4SW-002P16EU-COVER",
    vendor: "Shelly",
    description: "2PM Gen4 (Cover mode)",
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
    ] + shelly::switch_input_exposes(#{ sw1: 2, sw2: 3 }),
    extend: [
        shelly::device_endpoints([["sw1", 2], ["sw2", 3]]),
        shelly::window_covering(),
        shelly::custom_clusters(),
        shelly::rpc_setup(["2PMCoverInputMode", "CoverTiltAuto"]),
        shelly::wifi_setup(),
        identify(),
    ],
    configure: [
        zcl::for_endpoints([2, 3], [
            zcl::bind("genOnOff"),
            zcl::bind("genScenes"),
            zcl::read("genOnOffSwitchCfg", ["switchType"]),
        ]),
    ],
});
