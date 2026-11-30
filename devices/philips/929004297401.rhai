// Philips 929004297401 — Hue Devote S Ceiling Light Panel White & Color Ambiance (White)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004297401").

device(#{
    zigbee_model: ["929004297401", "929004297402", "929004297501"],
    model: "929004297401",
    vendor: "Philips",
    description: "Hue Devote S Ceiling Light Panel White & Color Ambiance (White)",
    white_label: [
        #{ vendor: "Philips", model: "929004297402", description: "Hue Devote S Ceiling Light White & Color Ambiance (White)", fingerprint: [#{ model_id: "929004297402" }] },
        #{ vendor: "Philips", model: "929004297501", description: "Hue Devote M Ceiling Light White & Color Ambiance (White)", fingerprint: [#{ model_id: "929004297501" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
