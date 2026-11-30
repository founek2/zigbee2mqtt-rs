// Scan Products 12502 — Zigbee 3.0 switch
// Port of the zigbee-herdsman-converters definition (src/devices/scanproducts.ts, "12502").

device(#{
    zigbee_model: ["12502"],
    model: "12502",
    vendor: "Scan Products",
    description: "Zigbee 3.0 switch",

    extend: [
        on_off(),
    ],
});
