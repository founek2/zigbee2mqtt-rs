// Immax 07008L — Neo SMART LED strip RGB + CCT, color, dimmable, Zigbee 3.0
// Port of the zigbee-herdsman-converters definition (src/devices/immax.ts, "07008L").

device(#{
    zigbee_model: ["IM-Z3.0-RGBCCT"],
    model: "07008L",
    vendor: "Immax",
    description: "Neo SMART LED strip RGB + CCT, color, dimmable, Zigbee 3.0",

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
