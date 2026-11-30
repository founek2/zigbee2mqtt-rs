// Nue / 3A HGZB-20A — Power plug
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "HGZB-20A").

device(#{
    zigbee_model: ["FNB56-SKT1JXN1.0"],
    model: "HGZB-20A",
    vendor: "Nue / 3A",
    description: "Power plug",

    extend: [
        on_off(),
    ],
});
