// Sylvania 74453 — LIGHTIFY LED soft white BR30
// Port of the zigbee-herdsman-converters definition (src/devices/sylvania.ts, "74453").

device(#{
    zigbee_model: ["BR30 W 10 year"],
    model: "74453",
    vendor: "Sylvania",
    description: "LIGHTIFY LED soft white BR30",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
