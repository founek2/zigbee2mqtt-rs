// EcoSmart D1532 — A19 soft white bulb
// Port of the zigbee-herdsman-converters definition (src/devices/ecosmart.ts, "D1532").

device(#{
    zigbee_model: ["\u0000\u0002\u0000\u0004\u0012 �P\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u000e"],
    model: "D1532",
    vendor: "EcoSmart",
    description: "A19 soft white bulb",

    extend: [
        light(),
    ],
});
