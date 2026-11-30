// Philips 5900131C5 — Hue Aphelion downlight
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5900131C5").

device(#{
    zigbee_model: ["LDT001"],
    model: "5900131C5",
    vendor: "Philips",
    description: "Hue Aphelion downlight",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
