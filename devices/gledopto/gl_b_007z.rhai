// Gledopto GL-B-007Z — Zigbee 6W E26/E27 Bulb RGB+CCT
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-B-007Z").

device(#{
    zigbee_model: ["GL-B-007Z"],
    model: "GL-B-007Z",
    vendor: "Gledopto",
    description: "Zigbee 6W E26/E27 Bulb RGB+CCT",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
