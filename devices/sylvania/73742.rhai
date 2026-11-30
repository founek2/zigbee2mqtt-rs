// Sylvania 73742 — LIGHTIFY LED adjustable white RT 5/6
// Port of the zigbee-herdsman-converters definition (src/devices/sylvania.ts, "73742").

device(#{
    zigbee_model: ["LIGHTIFY RT Tunable White", "RT TW"],
    model: "73742",
    vendor: "Sylvania",
    description: "LIGHTIFY LED adjustable white RT 5/6",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false } }),
    ],
});
