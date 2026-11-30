// Paulmann 291.45 — Smart Home Zigbee LED bulb 11W Matt E27 RGBWW
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "291.45").

device(#{
    fingerprint: [
        #{ model_id: "RGBWW", manufacturer_name: "Paulmann Licht GmbH", sw_build_id: "PIIC5A00" },
    ],
    model: "291.45",
    vendor: "Paulmann",
    description: "Smart Home Zigbee LED bulb 11W Matt E27 RGBWW",

    extend: [
        light(#{ color_temp: #{ range: [153, 454] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
