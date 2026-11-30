// Gledopto GL-G-007Z — Zigbee 9W garden lamp RGB+CCT
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-G-007Z").

device(#{
    zigbee_model: ["GL-G-007Z"],
    model: "GL-G-007Z",
    vendor: "Gledopto",
    description: "Zigbee 9W garden lamp RGB+CCT",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
