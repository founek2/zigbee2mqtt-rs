// Philips 5633031P9 — Hue Pillar Single Spotlight (White)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5633031P9").

device(#{
    zigbee_model: ["5633030P9", "5633031P9"],
    model: "5633031P9",
    vendor: "Philips",
    description: "Hue Pillar Single Spotlight (White)",
    white_label: [
        #{ vendor: "Philips", model: "5633030P9", description: "Hue Pillar Single Spotlight (Black)", fingerprint: [#{ model_id: "5633030P9" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
