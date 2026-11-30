// Paulmann 50394 — LED Filament Bulb tuneable white
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "50394").

device(#{
    zigbee_model: ["CCT light bulb", "CCT_light_bulb"],
    model: "50394",
    vendor: "Paulmann",
    description: "LED Filament Bulb tuneable white",

    extend: [
        light(#{ color_temp: #{ range: [153, 454] } }),
    ],
});
