// Nue / 3A HGZB-42-UK / HGZB-41 / HGZB-41-UK — Smart switch 1 or 2 gang
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "HGZB-42-UK / HGZB-41 / HGZB-41-UK").

device(#{
    zigbee_model: ["FNB56-ZSW01LX2.0"],
    model: "HGZB-42-UK / HGZB-41 / HGZB-41-UK",
    vendor: "Nue / 3A",
    description: "Smart switch 1 or 2 gang",

    extend: [
        on_off(),
    ],
});
