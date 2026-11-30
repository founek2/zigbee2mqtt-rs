// Philips 1741930V7 — Hue Calla outdoor
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "1741930V7").

device(#{
    zigbee_model: ["1741930V7"],
    model: "1741930V7",
    vendor: "Philips",
    description: "Hue Calla outdoor",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
