// Gledopto GL-S-004P — Zigbee 4W MR16 Bulb RGB+CCT (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-S-004P").

device(#{
    zigbee_model: ["GL-S-004P", "GL-S-005P"],
    model: "GL-S-004P",
    vendor: "Gledopto",
    description: "Zigbee 4W MR16 Bulb RGB+CCT (pro)",
    ota: true,

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] }, turns_off_at_brightness_1: true }),
    ],
});
