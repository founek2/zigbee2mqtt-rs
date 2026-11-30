// Philips 8720169264151 — Hue Slim recessed light 90mm (Black)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8720169264151").

device(#{
    zigbee_model: ["LCD009", "LCD010", "LCD011"],
    model: "8720169264151",
    vendor: "Philips",
    description: "Hue Slim recessed light 90mm (Black)",
    white_label: [
        #{ vendor: "Philips", model: "8720169264212", description: "Hue Slim recessed light 170mm (White)", fingerprint: [#{ model_id: "LCD010" }] },
        #{ vendor: "Philips", model: "8720169264274", description: "Hue Slim recessed light 170mm (Black)", fingerprint: [#{ model_id: "LCD011" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
