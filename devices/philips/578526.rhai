// Philips 578526 — Hue white ambiance extra bright high lumen dimmable LED smart retrofit recessed 6" downlight
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "578526").

device(#{
    zigbee_model: ["LTD017"],
    model: "578526",
    vendor: "Philips",
    description: "Hue white ambiance extra bright high lumen dimmable LED smart retrofit recessed 6\" downlight",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
