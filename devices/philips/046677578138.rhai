// Philips 046677578138 — Hue White ambiance BR30 E26
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "046677578138").

device(#{
    zigbee_model: ["LTB003"],
    model: "046677578138",
    vendor: "Philips",
    description: "Hue White ambiance BR30 E26",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
