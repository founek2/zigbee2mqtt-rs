// Iluminize 5144.21 — Single color wall mounted push button remote
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "5144.21").

device(#{
    zigbee_model: ["ZGRC-KEY-002"],
    model: "5144.21",
    vendor: "Iluminize",
    description: "Single color wall mounted push button remote",

    extend: [
        battery(#{ percentage_reporting: false }),
        identify(),
        commands_on_off(),
        commands_level_ctrl(),
        commands_color_ctrl(),
    ],
});
