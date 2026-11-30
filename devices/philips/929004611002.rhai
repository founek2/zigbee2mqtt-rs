// Philips 929004611002 — Hue Flux Outdoor strip light (6m)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004611002").

device(#{
    zigbee_model: ["929004611002", "929004611102"],
    model: "929004611002",
    vendor: "Philips",
    description: "Hue Flux Outdoor strip light (6m)",
    white_label: [
        #{ vendor: "Philips", model: "929004611102", description: "Hue Flux Outdoor strip light (10m)", fingerprint: [#{ model_id: "929004611102" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [50, 1000] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
