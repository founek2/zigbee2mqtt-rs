// Nue / 3A ZW-EC-01 — Zigbee smart curtain switch
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "ZW-EC-01").

device(#{
    zigbee_model: ["LXX60-CS27LX1.0"],
    model: "ZW-EC-01",
    vendor: "Nue / 3A",
    description: "Zigbee smart curtain switch",

    extend: [
        on_off(),
        force_power_source("Mains (single phase)"),
    ],
});
