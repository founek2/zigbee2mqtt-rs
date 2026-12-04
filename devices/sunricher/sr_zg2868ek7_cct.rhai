// Sunricher SR-ZG2868EK7-CCT — Zigbee lighting remote control
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG2868EK7-CCT").

device(#{
    zigbee_model: ["ZGRC-KEY-043"],
    model: "SR-ZG2868EK7-CCT",
    vendor: "Sunricher",
    description: "Zigbee lighting remote control",

    extend: [
        battery(),
        commands_on_off(),
        commands_level_ctrl(),
        commands_color_ctrl(),
        commands_scenes(),
    ],
});
