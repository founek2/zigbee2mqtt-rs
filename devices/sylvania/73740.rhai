// Sylvania 73740 — LIGHTIFY LED adjustable white BR30
// Port of the zigbee-herdsman-converters definition (src/devices/sylvania.ts, "73740").

device(#{
    zigbee_model: ["LIGHTIFY BR Tunable White", "BR30 TW"],
    model: "73740",
    vendor: "Sylvania",
    description: "LIGHTIFY LED adjustable white BR30",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
