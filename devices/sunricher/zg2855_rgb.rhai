// Sunricher ZG2855-RGB — DIM RGB 3 in 1 Zigbee remote
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "ZG2855-RGB").

device(#{
    zigbee_model: ["ZG2855-RGB"],
    model: "ZG2855-RGB",
    vendor: "Sunricher",
    description: "DIM RGB 3 in 1 Zigbee remote",

    extend: [
        battery(),
        commands_on_off(),
        commands_level_ctrl(),
        commands_color_ctrl(),
    ],
});
