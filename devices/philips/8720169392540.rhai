// Philips 8720169392540 — Hue Essential White and Color Ambiance GU10
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8720169392540").

device(#{
    zigbee_model: ["LCG008"],
    model: "8720169392540",
    vendor: "Philips",
    description: "Hue Essential White and Color Ambiance GU10",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 447] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
