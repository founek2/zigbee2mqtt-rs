// GE 22670 — Link smart LED light bulb, A19/BR30 soft white (2700K)
// Port of the zigbee-herdsman-converters definition (src/devices/ge.ts, "22670").

device(#{
    zigbee_model: ["ZLL Light"],
    model: "22670",
    vendor: "GE",
    description: "Link smart LED light bulb, A19/BR30 soft white (2700K)",

    extend: [
        light(),
    ],
});
