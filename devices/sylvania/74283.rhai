// Sylvania 74283 — LIGHTIFY LED soft white dimmable A19
// Port of the zigbee-herdsman-converters definition (src/devices/sylvania.ts, "74283").

device(#{
    zigbee_model: ["LIGHTIFY A19 ON/OFF/DIM", "LIGHTIFY A19 ON/OFF/DIM 10 Year"],
    model: "74283",
    vendor: "Sylvania",
    description: "LIGHTIFY LED soft white dimmable A19",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
