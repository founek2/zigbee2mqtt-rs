// Heimgard Technologies HC-BPW4-1 — Wireless Switch 4 Chanel
// Port of the zigbee-herdsman-converters definition (src/devices/heimgard_technologies.ts, "HC-BPW4-1").

device(#{
    zigbee_model: ["HC-BPW4-1"],
    model: "HC-BPW4-1",
    vendor: "Heimgard Technologies",
    description: "Wireless Switch 4 Chanel",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2]] }),
        battery(),
        commands_on_off(#{ endpoint_names: ["1", "2"] }),
        commands_level_ctrl(#{ endpoint_names: ["1", "2"] }),
        commands_color_ctrl(#{ endpoint_names: ["1", "2"] }),
    ],
});
