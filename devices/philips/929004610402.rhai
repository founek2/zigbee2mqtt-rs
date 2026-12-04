// Philips 929004610402 — Hue White and Color Lightstrip Flux (3m)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004610402").

device(#{
    zigbee_model: ["929004610401", "929004610402", "929004610403", "929004610502", "929004610601", "929004610602", "929004610702", "929004610802"],
    model: "929004610402",
    vendor: "Philips",
    description: "Hue White and Color Lightstrip Flux (3m)",
    white_label: [
        #{ vendor: "Philips", model: "929004610502", description: "Hue White and Color Lightstrip Flux (4m)", fingerprint: [#{ model_id: "929004610502" }] },
        #{ vendor: "Philips", model: "929004610603", description: "Hue White and Color Lightstrip Flux (5m)", fingerprint: [#{ model_id: "929004610603" }] },
        #{ vendor: "Philips", model: "929004610602", description: "Hue White and Color Lightstrip Flux (5m)", fingerprint: [#{ model_id: "929004610602" }] },
        #{ vendor: "Philips", model: "929004610601", description: "Hue White and Color Lightstrip Flux (16ft)", fingerprint: [#{ model_id: "929004610601" }] },
        #{ vendor: "Philips", model: "929004610702", description: "Hue White and Color Lightstrip Flux (6m)", fingerprint: [#{ model_id: "929004610702" }] },
        #{ vendor: "Philips", model: "929004610802", description: "Hue White and Color Lightstrip Flux (10m)", fingerprint: [#{ model_id: "929004610802" }] },
        #{ vendor: "Philips", model: "929004610401", description: "Hue White and Color Lightstrip Flux (10ft)", fingerprint: [#{ model_id: "929004610401" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [50, 1000] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
