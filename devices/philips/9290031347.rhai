// Philips 9290031347 — Hue white ambiance extra bright high lumen dimmable LED smart retrofit recessed 4" downlight
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290031347").

device(#{
    zigbee_model: ["LTD016"],
    model: "9290031347",
    vendor: "Philips",
    description: "Hue white ambiance extra bright high lumen dimmable LED smart retrofit recessed 4\" downlight",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
