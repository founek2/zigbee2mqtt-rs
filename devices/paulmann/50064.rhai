// Paulmann 50064 — SmartHome led spot
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "50064").

device(#{
    zigbee_model: ["CCT light", "CCT_light", "CCT light "],
    fingerprint: [
        #{ model_id: "CCT Light", manufacturer_name: "Paulmann lamp" },
        #{ model_id: "CCT", manufacturer_name: "Paulmann Licht GmbH" },
    ],
    model: "50064",
    vendor: "Paulmann",
    description: "SmartHome led spot",

    extend: [
        light(#{ color_temp: #{  } }),
    ],
});
