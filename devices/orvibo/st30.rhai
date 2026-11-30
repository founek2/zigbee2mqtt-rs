// ORVIBO ST30 — Temperature & humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "ST30").

device(#{
    zigbee_model: ["898ca74409a740b28d5841661e72268d", "50938c4c3c0b4049923cd5afbc151bde"],
    model: "ST30",
    vendor: "ORVIBO",
    description: "Temperature & humidity sensor",

    extend: [
        battery(),
        humidity(),
        temperature(),
    ],
});
