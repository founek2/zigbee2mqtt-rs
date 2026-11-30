// Philips 8718696175798 — Philips Hue Adore Bathroom Mirror Light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8718696175798").

device(#{
    zigbee_model: ["3402931P7", "3418231P6"],
    model: "8718696175798",
    vendor: "Philips",
    description: "Philips Hue Adore Bathroom Mirror Light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
