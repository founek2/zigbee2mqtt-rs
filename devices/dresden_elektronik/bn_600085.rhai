// Dresden Elektronik BN-600085 — 3 part zigbee powered scene switch
// Port of the zigbee-herdsman-converters definition (src/devices/dresden_elektronik.ts, "BN-600085").

device(#{
    zigbee_model: ["Scene Switch"],
    model: "BN-600085",
    vendor: "Dresden Elektronik",
    description: "3 part zigbee powered scene switch",
    ota: true,

    extend: [
        commands_on_off(),
        commands_level_ctrl(),
        commands_color_ctrl(),
        commands_scenes(),
    ],
});
