// Iluminize 5144.01 — RGB CCT 3 in 1 Remote Controller
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "5144.01").

device(#{
    zigbee_model: ["ZGRC-KEY-005"],
    model: "5144.01",
    vendor: "Iluminize",
    description: "RGB CCT 3 in 1 Remote Controller",

    extend: [
        battery(#{ percentage_reporting: false }),
        identify(),
        commands_on_off(),
        commands_level_ctrl(),
        commands_color_ctrl(),
    ],
});
