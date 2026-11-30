// Gledopto GL-MC-001 — Zigbee USB Mini LED Controller RGB+CCT
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-MC-001").

device(#{
    zigbee_model: ["GL-MC-001"],
    model: "GL-MC-001",
    vendor: "Gledopto",
    description: "Zigbee USB Mini LED Controller RGB+CCT",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
