// Philips 929004276902 — Hue Neon Outdoor Lightstrip (3m)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004276902").

device(#{
    zigbee_model: ["929004276902", "929004277002", "929004277004", "929004277102"],
    model: "929004276902",
    vendor: "Philips",
    description: "Hue Neon Outdoor Lightstrip (3m)",
    white_label: [
        #{ vendor: "Philips", model: "929004277002", description: "Hue Neon Outdoor Lightstrip (5m)", fingerprint: [#{ model_id: "929004277002" }] },
        #{ vendor: "Philips", model: "929004277004", description: "Hue Neon Outdoor Lightstrip (5m)", fingerprint: [#{ model_id: "929004277004" }] },
        #{ vendor: "Philips", model: "929004277102", description: "Hue Neon Outdoor Lightstrip (10m)", fingerprint: [#{ model_id: "929004277102" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [50, 1000] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
