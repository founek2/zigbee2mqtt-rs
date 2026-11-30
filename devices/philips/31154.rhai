// Philips 31154 — Hue phoenix table lamp
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "31154").

device(#{
    zigbee_model: ["HML005"],
    model: "31154",
    vendor: "Philips",
    description: "Hue phoenix table lamp",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
