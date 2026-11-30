// Paulmann 94191 — Plug & shine LED strip
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "94191").

device(#{
    fingerprint: [
        #{ model_id: "RGBW Controller", manufacturer_name: "Paulmann Licht" },
    ],
    model: "94191",
    vendor: "Paulmann",
    description: "Plug & shine LED strip",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
