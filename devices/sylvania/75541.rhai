// Sylvania 75541 — SMART+ Outdoor Accent RGB lighting kit
// Port of the zigbee-herdsman-converters definition (src/devices/sylvania.ts, "75541").

device(#{
    zigbee_model: ["Outdoor Accent RGB", "Outdoor Accent Light RGB"],
    model: "75541",
    vendor: "Sylvania",
    description: "SMART+ Outdoor Accent RGB lighting kit",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
