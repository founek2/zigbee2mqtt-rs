// Gledopto GL-S-014P — Zigbee 5W MR16 bulb RGB+CCT (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-S-014P").

device(#{
    zigbee_model: ["GL-S-014P"],
    model: "GL-S-014P",
    vendor: "Gledopto",
    description: "Zigbee 5W MR16 bulb RGB+CCT (pro)",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{ range: [158, 500] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
