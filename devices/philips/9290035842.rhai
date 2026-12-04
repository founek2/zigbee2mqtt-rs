// Philips 9290035842 — Garnea White Ambience Downlight
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290035842").

device(#{
    zigbee_model: ["LTD020", "LTD021", "LTD022"],
    model: "9290035842",
    vendor: "Philips",
    description: "Garnea White Ambience Downlight",
    white_label: [
        #{ vendor: "Philips", model: "929003123801", description: "Garnea White Ambience Downlight", fingerprint: [#{ model_id: "LTD020" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
