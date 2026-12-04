// Philips 929003117801 — Hue Perifo Wall Light, 3 spotlights (White)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003117801").

device(#{
    zigbee_model: ["929003117701", "929003117801"],
    model: "929003117801",
    vendor: "Philips",
    description: "Hue Perifo Wall Light, 3 spotlights (White)",
    white_label: [
        #{ vendor: "Philips", model: "929003117701", description: "Hue Perifo Wall Light, 3 spotlights (Black)", fingerprint: [#{ model_id: "929003117701" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
