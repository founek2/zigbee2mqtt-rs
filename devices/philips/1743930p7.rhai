// Philips 1743930P7 — Hue Outdoor Econic wall lantern
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "1743930P7").

device(#{
    zigbee_model: ["1743930P7", "1744030P7", "1744030V7", "1743930V7"],
    model: "1743930P7",
    vendor: "Philips",
    description: "Hue Outdoor Econic wall lantern",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
