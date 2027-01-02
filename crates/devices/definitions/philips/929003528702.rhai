// Philips 929003528702 — Hue Sana wall light
// Not in zigbee-herdsman-converters 26.139.0. From ZHA's quirk zhaquirks/philips/hue_light.py
// (zha-quirks 2.6.0), which names it and adds the Hue cluster on endpoint 11, as for the Hue Sana
// wall lights zigbee2mqtt has (929003053001, 929003052901): the same light as theirs.

device(#{
    zigbee_model: ["929003528702"],
    model: "929003528702",
    vendor: "Philips",
    description: "Hue Sana wall light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
