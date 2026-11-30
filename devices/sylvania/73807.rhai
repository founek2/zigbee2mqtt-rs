// Sylvania 73807 — LIGHTIFY LED soft white dimmable BR30
// Port of the zigbee-herdsman-converters definition (src/devices/sylvania.ts, "73807").

device(#{
    zigbee_model: ["LIGHTIFY BR ON/OFF/DIM"],
    model: "73807",
    vendor: "Sylvania",
    description: "LIGHTIFY LED soft white dimmable BR30",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
