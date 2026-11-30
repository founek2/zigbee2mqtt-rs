// Philips 915005988602 — Hue Play gradient light tube large
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005988602").

device(#{
    zigbee_model: ["915005988602"],
    model: "915005988602",
    vendor: "Philips",
    description: "Hue Play gradient light tube large",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
