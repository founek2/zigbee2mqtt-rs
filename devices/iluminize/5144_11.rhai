// Iluminize 5144.11 — Zigbee 3.0 wall dimmer with switches
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "5144.11").

device(#{
    zigbee_model: ["ZGRC-KEY-001"],
    model: "5144.11",
    vendor: "Iluminize",
    description: "Zigbee 3.0 wall dimmer with switches",

    extend: [
        battery(#{ percentage_reporting: false }),
        identify(),
        commands_on_off(),
        commands_level_ctrl(),
    ],
});
