// Philips 929004582001 — Hue Festavia globe outdoor string lights (21 meter with 30 bulbs)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004582001").

device(#{
    zigbee_model: ["LCX027"],
    model: "929004582001",
    vendor: "Philips",
    description: "Hue Festavia globe outdoor string lights (21 meter with 30 bulbs)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [50, 1000] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
