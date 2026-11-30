// Paulmann 371232040 — LED panels
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "371232040").

device(#{
    zigbee_model: ["371232040"],
    model: "371232040",
    vendor: "Paulmann",
    description: "LED panels",

    extend: [
        light(#{ color_temp: #{ range: [153, 350] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
