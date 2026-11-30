// Philips 915005998101 — Hue white ambiance pendant black Enrave
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005998101").

device(#{
    zigbee_model: ["915005998101"],
    model: "915005998101",
    vendor: "Philips",
    description: "Hue white ambiance pendant black Enrave",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
