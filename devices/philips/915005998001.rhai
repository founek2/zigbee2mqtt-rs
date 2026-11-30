// Philips 915005998001 — Hue white ambiance pendant white Enrave
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005998001").

device(#{
    zigbee_model: ["915005998001"],
    model: "915005998001",
    vendor: "Philips",
    description: "Hue white ambiance pendant white Enrave",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
