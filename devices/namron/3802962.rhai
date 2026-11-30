// Namron 3802962 — LED 9W RGBW E27
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "3802962").

device(#{
    zigbee_model: ["3802962"],
    model: "3802962",
    vendor: "Namron",
    description: "LED 9W RGBW E27",

    extend: [
        light(#{ color_temp: #{  }, color: true, turns_off_at_brightness_1: true }),
    ],
});
