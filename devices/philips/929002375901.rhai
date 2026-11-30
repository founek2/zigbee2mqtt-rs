// Philips 929002375901 — Hue Bloom with Bluetooth (White) - EU/UK
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002375901").

device(#{
    zigbee_model: ["929002375901"],
    model: "929002375901",
    vendor: "Philips",
    description: "Hue Bloom with Bluetooth (White) - EU/UK",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
