// Gledopto GL-S-003Z — Zigbee 5W GU10 Bulb RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-S-003Z").

device(#{
    zigbee_model: ["GL-S-003Z"],
    model: "GL-S-003Z",
    vendor: "Gledopto",
    description: "Zigbee 5W GU10 Bulb RGBW",
    endpoints: |device| #{ "default": if device.get_endpoint(12) != () { 12 } else { 11 } },

    extend: [
        gledopto_light(#{ power_on_behavior: false, color: #{ modes: ["xy", "hs"] } }),
    ],
});
