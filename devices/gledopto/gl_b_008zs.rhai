// Gledopto GL-B-008ZS — Zigbee 12W E26/E27 Bulb RGB+CCT (plus)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-B-008ZS").

device(#{
    zigbee_model: ["GL-B-008ZS"],
    model: "GL-B-008ZS",
    vendor: "Gledopto",
    description: "Zigbee 12W E26/E27 Bulb RGB+CCT (plus)",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
