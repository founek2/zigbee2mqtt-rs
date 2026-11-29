// Tuya TS0504A — RGBW LED controller
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0504A").

device(#{
    zigbee_model: ["TS0504A"],
    model: "TS0504A",
    vendor: "Tuya",
    description: "RGBW LED controller",

    extend: [
        tuya::light(#{ color_temp: #{  }, color: true }),
    ],
});
