// JIAWEN K2RGBW01 — Wireless Bulb E27 9W RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/jiawen.ts, "K2RGBW01").

device(#{
    zigbee_model: ["FB56-ZCW08KU1.1", "FB56-ZCW08KU1.0"],
    model: "K2RGBW01",
    vendor: "JIAWEN",
    description: "Wireless Bulb E27 9W RGBW",

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
