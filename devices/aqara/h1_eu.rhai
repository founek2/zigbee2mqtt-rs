// Aqara H1-EU — Pro track light
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "H1-EU").

device(#{
    zigbee_model: ["lumi.light.acn006"],
    model: "H1-EU",
    vendor: "Aqara",
    description: "Pro track light",

    extend: [
        light(#{ color_temp: #{ range: [166, 370] } }),
    ],
});
