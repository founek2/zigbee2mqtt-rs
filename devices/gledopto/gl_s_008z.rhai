// Gledopto GL-S-008Z — Zigbee 5W PAR16 Bulb RGB+CCT
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-S-008Z").

device(#{
    zigbee_model: ["GL-S-008Z"],
    model: "GL-S-008Z",
    vendor: "Gledopto",
    description: "Zigbee 5W PAR16 Bulb RGB+CCT",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
