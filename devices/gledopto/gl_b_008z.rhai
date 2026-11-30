// Gledopto GL-B-008Z — Zigbee 12W E26/E27 Bulb RGB+CCT
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-B-008Z").

device(#{
    zigbee_model: ["GL-B-008Z"],
    model: "GL-B-008Z",
    vendor: "Gledopto",
    description: "Zigbee 12W E26/E27 Bulb RGB+CCT",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
