// Paulmann 371000002 — Amaris LED panels
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "371000002").

device(#{
    zigbee_model: ["371000002"],
    fingerprint: [
        #{ model_id: "RGBW", manufacturer_name: "Paulmann Licht" },
    ],
    model: "371000002",
    vendor: "Paulmann",
    description: "Amaris LED panels",

    extend: [
        light(#{ color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
