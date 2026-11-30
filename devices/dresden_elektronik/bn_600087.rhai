// Dresden Elektronik BN-600087 — 2 part zigbee powered light switch
// Port of the zigbee-herdsman-converters definition (src/devices/dresden_elektronik.ts, "BN-600087").

device(#{
    zigbee_model: ["Lighting Switch"],
    model: "BN-600087",
    vendor: "Dresden Elektronik",
    description: "2 part zigbee powered light switch",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2]] }),
        commands_on_off(#{ endpoint_names: ["1", "2"] }),
        commands_level_ctrl(#{ endpoint_names: ["1", "2"] }),
        commands_color_ctrl(#{ endpoint_names: ["1", "2"] }),
        battery(),
    ],
});
