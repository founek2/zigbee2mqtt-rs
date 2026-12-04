// Philips 929003117201 — Hue Perifo ceiling light, 3 pendant (White)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003117201").

device(#{
    zigbee_model: ["929003117101", "929003117201"],
    model: "929003117201",
    vendor: "Philips",
    description: "Hue Perifo ceiling light, 3 pendant (White)",
    white_label: [
        #{ vendor: "Philips", model: "929003117101", description: "Hue Perifo ceiling light, 3 pendant (Black)", fingerprint: [#{ model_id: "929003117101" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
