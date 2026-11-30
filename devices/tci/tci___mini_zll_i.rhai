// TCI TCI - Mini ZLL I — Dali 1-10V driver
// Port of the zigbee-herdsman-converters definition (src/devices/tci.ts, "TCI - Mini ZLL I").

device(#{
    zigbee_model: ["TCI - Mini ZLL I"],
    model: "TCI - Mini ZLL I",
    vendor: "TCI",
    description: "Dali 1-10V driver",

    extend: [
        light(),
        commands_on_off(),
        commands_level_ctrl(),
    ],
});
