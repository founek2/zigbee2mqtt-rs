// Gledopto GL-B-007ZS — Zigbee 6W E26/E27 Bulb RGB+CCT (plus)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-B-007ZS").

device(#{
    zigbee_model: ["GL-B-007ZS"],
    model: "GL-B-007ZS",
    vendor: "Gledopto",
    description: "Zigbee 6W E26/E27 Bulb RGB+CCT (plus)",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
