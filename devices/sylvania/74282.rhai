// Sylvania 74282 — Smart Home adjustable white MR16 LED bulb
// Port of the zigbee-herdsman-converters definition (src/devices/sylvania.ts, "74282").

device(#{
    zigbee_model: ["MR16 TW"],
    model: "74282",
    vendor: "Sylvania",
    description: "Smart Home adjustable white MR16 LED bulb",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false } }),
    ],
});
