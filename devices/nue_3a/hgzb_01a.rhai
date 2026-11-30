// Nue / 3A HGZB-01A — Smart in-wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "HGZB-01A").

device(#{
    zigbee_model: ["FNB56-ZSW23HG1.1", "LXN56-LC27LX1.1", "LXN56-LC27LX1.3"],
    model: "HGZB-01A",
    vendor: "Nue / 3A",
    description: "Smart in-wall switch",

    extend: [
        on_off(),
    ],
});
