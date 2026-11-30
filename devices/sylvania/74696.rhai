// Sylvania 74696 — LIGHTIFY LED soft white dimmable A19
// Port of the zigbee-herdsman-converters definition (src/devices/sylvania.ts, "74696").

device(#{
    zigbee_model: ["A19 W 10 year"],
    model: "74696",
    vendor: "Sylvania",
    description: "LIGHTIFY LED soft white dimmable A19",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
