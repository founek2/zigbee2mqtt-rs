// Philips RDM005 — Hue smart button
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "RDM005").

device(#{
    zigbee_model: ["RDM005"],
    model: "RDM005",
    vendor: "Philips",
    description: "Hue smart button",

    extend: [
        battery(),
        commands_on_off(),
        commands_level_ctrl(),
    ],
});
