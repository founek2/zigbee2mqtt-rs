// Philips 929004308301 — Hue Turaco outdoor wall light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004308301").

device(#{
    zigbee_model: ["929004308301"],
    model: "929004308301",
    vendor: "Philips",
    description: "Hue Turaco outdoor wall light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [50, 1000] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
