// Philips 929002376001 — Hue Bloom with Bluetooth (Black)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002376001").

device(#{
    zigbee_model: ["929002376001"],
    model: "929002376001",
    vendor: "Philips",
    description: "Hue Bloom with Bluetooth (Black)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
