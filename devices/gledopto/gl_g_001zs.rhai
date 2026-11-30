// Gledopto GL-G-001ZS — Zigbee 12W Garden Lamp RGB+CCT (plus)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-G-001ZS").

device(#{
    zigbee_model: ["GL-G-001ZS"],
    model: "GL-G-001ZS",
    vendor: "Gledopto",
    description: "Zigbee 12W Garden Lamp RGB+CCT (plus)",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
