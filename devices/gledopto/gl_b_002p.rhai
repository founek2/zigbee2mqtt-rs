// Gledopto GL-B-002P — Zigbee smart filament LED bulb
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-B-002P").

device(#{
    zigbee_model: ["GL-B-002P"],
    model: "GL-B-002P",
    vendor: "Gledopto",
    description: "Zigbee smart filament LED bulb",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{ range: [158, 495] } }),
    ],
});
