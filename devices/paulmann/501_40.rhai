// Paulmann 501.40 — RGB remote control
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "501.40").

device(#{
    zigbee_model: ["501.40", "50140"],
    model: "501.40",
    vendor: "Paulmann",
    description: "RGB remote control",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4]] }),
        battery(),
        commands_on_off(),
        commands_level_ctrl(),
        commands_color_ctrl(),
        commands_scenes(),
    ],
});
