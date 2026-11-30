// GE PSB19-SW27 — Link smart LED light bulb, A19 soft white (2700K)
// Port of the zigbee-herdsman-converters definition (src/devices/ge.ts, "PSB19-SW27").

device(#{
    zigbee_model: ["SoftWhite"],
    model: "PSB19-SW27",
    vendor: "GE",
    description: "Link smart LED light bulb, A19 soft white (2700K)",

    extend: [
        light(),
    ],
});
