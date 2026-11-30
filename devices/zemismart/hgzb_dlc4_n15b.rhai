// Zemismart HGZB-DLC4-N15B — RGB LED downlight
// Port of the zigbee-herdsman-converters definition (src/devices/zemismart.ts, "HGZB-DLC4-N15B").

device(#{
    zigbee_model: ["LXT56-LS27LX1.6"],
    model: "HGZB-DLC4-N15B",
    vendor: "Zemismart",
    description: "RGB LED downlight",

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
