// Sylvania 72569 — SMART+ Zigbee adjustable white edge-lit under cabinet light
// Port of the zigbee-herdsman-converters definition (src/devices/sylvania.ts, "72569").

device(#{
    zigbee_model: ["Edge-lit Under Cabinet TW", "LIGHTIFY Conv Under Cabinet TW"],
    model: "72569",
    vendor: "Sylvania",
    description: "SMART+ Zigbee adjustable white edge-lit under cabinet light",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false } }),
    ],
});
