// Immax 07115L — Neo SMART LED E27 9W RGB + CCT, dimmable, Zigbee 3.0
// Port of the zigbee-herdsman-converters definition (src/devices/immax.ts, "07115L").

device(#{
    zigbee_model: ["Bulb-RGB+CCT-ZB3.0"],
    model: "07115L",
    vendor: "Immax",
    description: "Neo SMART LED E27 9W RGB + CCT, dimmable, Zigbee 3.0",

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
