// Bankamp 2189/1-xx — Ceiling light (e.g. Grazia, Grand)
// Port of the zigbee-herdsman-converters definition (src/devices/bankamp.ts, "2189/1-xx").

device(#{
    zigbee_model: ["Bankamp Dimm-Leuchte"],
    model: "2189/1-xx",
    vendor: "Bankamp",
    description: "Ceiling light (e.g. Grazia, Grand)",

    extend: [
        light(),
    ],
});
