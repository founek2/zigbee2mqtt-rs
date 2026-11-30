// GE PQC19-DY01 — Link smart LED light bulb, A19/BR30 cold white (5000K)
// Port of the zigbee-herdsman-converters definition (src/devices/ge.ts, "PQC19-DY01").

device(#{
    zigbee_model: ["Daylight"],
    model: "PQC19-DY01",
    vendor: "GE",
    description: "Link smart LED light bulb, A19/BR30 cold white (5000K)",

    extend: [
        light(),
    ],
});
