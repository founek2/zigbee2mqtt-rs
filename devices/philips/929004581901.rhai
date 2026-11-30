// Philips 929004581901 — Hue Festavia globe outdoor string lights (14 meter with 20 bulbs)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004581901").

device(#{
    zigbee_model: ["LCX028", "LCX025", "LCX024"],
    model: "929004581901",
    vendor: "Philips",
    description: "Hue Festavia globe outdoor string lights (14 meter with 20 bulbs)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [50, 1000] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
