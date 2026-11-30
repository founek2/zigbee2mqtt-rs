// Philips 915005997701 — Hue Devere L white ambiance white & dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005997701").

device(#{
    zigbee_model: ["915005997701"],
    model: "915005997701",
    vendor: "Philips",
    description: "Hue Devere L white ambiance white & dimmer",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
