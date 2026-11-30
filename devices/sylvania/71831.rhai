// Sylvania 71831 — Smart Home adjustable white A19 LED bulb
// Port of the zigbee-herdsman-converters definition (src/devices/sylvania.ts, "71831").

device(#{
    zigbee_model: ["A19 TW 10 year"],
    model: "71831",
    vendor: "Sylvania",
    description: "Smart Home adjustable white A19 LED bulb",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false } }),
    ],
});
