// Sylvania 72567 — SMART+ Zigbee adjustable white edge-lit flush mount light
// Port of the zigbee-herdsman-converters definition (src/devices/sylvania.ts, "72567").

device(#{
    zigbee_model: ["Flushmount TW"],
    model: "72567",
    vendor: "Sylvania",
    description: "SMART+ Zigbee adjustable white edge-lit flush mount light",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false } }),
    ],
});
