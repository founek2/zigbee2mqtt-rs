// Philips 929001953301 — Hue white ambiance GU10 with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929001953301").

device(#{
    zigbee_model: ["LTG002"],
    model: "929001953301",
    vendor: "Philips",
    description: "Hue white ambiance GU10 with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
