// Philips 929004320901 — Hue Play Table lamp
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004320901").

device(#{
    zigbee_model: ["929004320901"],
    model: "929004320901",
    vendor: "Philips",
    description: "Hue Play Table lamp",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
