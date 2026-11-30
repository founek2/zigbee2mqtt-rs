// Philips 929003052701 — Hue Flourish white and color ambiance ceiling light with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003052701").

device(#{
    zigbee_model: ["929003052701"],
    model: "929003052701",
    vendor: "Philips",
    description: "Hue Flourish white and color ambiance ceiling light with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
