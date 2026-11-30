// Philips 929004276602 — Hue White and Color Lightstrip Ultra Bright (3m)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004276602").

device(#{
    zigbee_model: ["929004276602", "929004276603", "929004276702", "929004276802"],
    model: "929004276602",
    vendor: "Philips",
    description: "Hue White and Color Lightstrip Ultra Bright (3m)",
    white_label: [
        #{ vendor: "Philips", model: "929004276702", description: "Hue White and Color Lightstrip Ultra Bright (5m)", fingerprint: [#{ model_id: "929004276702" }] },
        #{ vendor: "Philips", model: "929004276802", description: "Hue White and Color Lightstrip Ultra Bright (10m)", fingerprint: [#{ model_id: "929004276802" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [50, 1000] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
