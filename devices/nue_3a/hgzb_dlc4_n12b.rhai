// Nue / 3A HGZB-DLC4-N12B — RGB LED downlight
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "HGZB-DLC4-N12B").

device(#{
    zigbee_model: ["NUET56-DL27LX1.2"],
    model: "HGZB-DLC4-N12B",
    vendor: "Nue / 3A",
    description: "RGB LED downlight",

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
