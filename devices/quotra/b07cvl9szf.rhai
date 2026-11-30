// Quotra B07CVL9SZF — Dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/quotra.ts, "B07CVL9SZF").

device(#{
    zigbee_model: ["Dimmer_us"],
    model: "B07CVL9SZF",
    vendor: "Quotra",
    description: "Dimmer",

    extend: [
        light(),
    ],
});
