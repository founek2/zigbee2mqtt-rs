// Philips 929003812301 — Runner single spotlight (White)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003812301").

device(#{
    zigbee_model: ["929003812301"],
    model: "929003812301",
    vendor: "Philips",
    description: "Runner single spotlight (White)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
