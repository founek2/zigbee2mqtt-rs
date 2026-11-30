// Paulmann 948.47/29165 — RGBW light
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "948.47/29165").

device(#{
    fingerprint: [
        #{ model_id: "RGBW", manufacturer_name: "Paulmann Licht GmbH" },
    ],
    model: "948.47/29165",
    vendor: "Paulmann",
    description: "RGBW light",

    extend: [
        light(#{ color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
