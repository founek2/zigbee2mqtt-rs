// Gledopto GL-B-001ZS — Zigbee 4W E12/E14 Bulb RGB+CCT (plus)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-B-001ZS").

device(#{
    zigbee_model: ["GL-B-001ZS"],
    model: "GL-B-001ZS",
    vendor: "Gledopto",
    description: "Zigbee 4W E12/E14 Bulb RGB+CCT (plus)",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
