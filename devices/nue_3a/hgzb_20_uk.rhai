// Nue / 3A HGZB-20-UK — Power plug
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "HGZB-20-UK").

device(#{
    zigbee_model: ["LXN56-0S27LX1.1", "LXN56-0S27LX1.2", "LXN56-0S27LX1.3"],
    model: "HGZB-20-UK",
    vendor: "Nue / 3A",
    description: "Power plug",

    extend: [
        on_off(),
    ],
});
