// Nue / 3A HGZB-41 — Smart one gang wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "HGZB-41").

device(#{
    zigbee_model: ["FB56+ZSW1GKJ2.5", "LXN-1S27LX1.0", "FB56+ZSW1GKJ2.7"],
    model: "HGZB-41",
    vendor: "Nue / 3A",
    description: "Smart one gang wall switch",

    extend: [
        on_off(),
    ],
});
