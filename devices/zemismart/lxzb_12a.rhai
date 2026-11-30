// Zemismart LXZB-12A — RGB LED downlight
// Port of the zigbee-herdsman-converters definition (src/devices/zemismart.ts, "LXZB-12A").

device(#{
    zigbee_model: ["NUET56-DL27LX1.1"],
    model: "LXZB-12A",
    vendor: "Zemismart",
    description: "RGB LED downlight",

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
