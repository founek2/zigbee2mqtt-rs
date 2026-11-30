// Philips 4090531P9 — Hue Flourish white and color ambiance ceiling light with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4090531P9").

device(#{
    zigbee_model: ["4090531P9", "929003053601", "929003053501"],
    model: "4090531P9",
    vendor: "Philips",
    description: "Hue Flourish white and color ambiance ceiling light with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
