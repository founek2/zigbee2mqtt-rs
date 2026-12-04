// EGLO 99106 — Connect-Z motion (PIR) sensor
// Port of the zigbee-herdsman-converters definition (src/devices/eglo.ts, "99106").

device(#{
    fingerprint: [
        #{ type: "EndDevice", manufacturer_id: 4417, model_id: "TLSR82xx", endpoints: [#{ id: 1, profile_id: 260, device_id: 263, input_clusters: [0, 3, 4, 4096], output_clusters: [0, 3, 4, 5, 6, 8, 768, 4096] }] },
    ],
    model: "99106",
    vendor: "EGLO",
    description: "Connect-Z motion (PIR) sensor",

    exposes: [
        e::action(["on", "brightness_move_to_level", "color_temperature_move"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_move_to_level(), fz::command_move_to_color_temp()],
});
