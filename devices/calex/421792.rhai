// Calex 421792 — LED A60 Zigbee RGB lamp
// Port of the zigbee-herdsman-converters definition (src/devices/calex.ts, "421792").

device(#{
    zigbee_model: ["EC-Z3.0-RGBW"],
    model: "421792",
    vendor: "Calex",
    description: "LED A60 Zigbee RGB lamp",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
