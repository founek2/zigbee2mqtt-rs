// Climax PRL-1ZBS-12/24V — Zigbee 12-24V relay controller
// Port of the zigbee-herdsman-converters definition (src/devices/climax.ts, "PRL-1ZBS-12/24V").

device(#{
    zigbee_model: ["PRL_00.00.03.04TC"],
    model: "PRL-1ZBS-12/24V",
    vendor: "Climax",
    description: "Zigbee 12-24V relay controller",

    extend: [
        identify(),
        on_off(),
        force_power_source("Mains (single phase)"),
    ],
});
