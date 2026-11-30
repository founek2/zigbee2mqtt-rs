// Gledopto GL-G-001Z — Zigbee 12W Garden Lamp RGB+CCT
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-G-001Z").

device(#{
    zigbee_model: ["GL-G-001Z"],
    model: "GL-G-001Z",
    vendor: "Gledopto",
    description: "Zigbee 12W Garden Lamp RGB+CCT",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
