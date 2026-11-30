// Immax 07004D/07005L — Neo SMART LED E27/E14 color, dimmable, Zigbee 3.0
// Port of the zigbee-herdsman-converters definition (src/devices/immax.ts, "07004D/07005L").

device(#{
    zigbee_model: ["IM-Z3.0-RGBW"],
    model: "07004D/07005L",
    vendor: "Immax",
    description: "Neo SMART LED E27/E14 color, dimmable, Zigbee 3.0",

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
