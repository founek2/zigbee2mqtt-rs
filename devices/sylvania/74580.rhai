// Sylvania 74580 — Smart Home soft white PAR38 outdoor bulb
// Port of the zigbee-herdsman-converters definition (src/devices/sylvania.ts, "74580").

device(#{
    zigbee_model: ["PAR38 W 10 year"],
    model: "74580",
    vendor: "Sylvania",
    description: "Smart Home soft white PAR38 outdoor bulb",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
