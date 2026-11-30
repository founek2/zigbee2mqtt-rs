// Gledopto GL-B-001Z — Zigbee 4W E12/E14 Bulb RGB+CCT
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-B-001Z").

device(#{
    zigbee_model: ["GL-B-001Z"],
    model: "GL-B-001Z",
    vendor: "Gledopto",
    description: "Zigbee 4W E12/E14 Bulb RGB+CCT",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
