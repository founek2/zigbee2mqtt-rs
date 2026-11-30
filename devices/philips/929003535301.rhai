// Philips 929003535301 — Hue Festavia gradient light string 250 (1st-gen)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003535301").

device(#{
    zigbee_model: ["LCX012", "LCX015", "LCX016", "LCX017"],
    model: "929003535301",
    vendor: "Philips",
    description: "Hue Festavia gradient light string 250 (1st-gen)",
    white_label: [
        #{ vendor: "Philips", model: "9290036744", description: "Hue Festavia gradient light string 250", fingerprint: [#{ model_id: "LXC015" }] },
        #{ vendor: "Philips", model: "9290036745", description: "Hue Festavia gradient light string 100", fingerprint: [#{ model_id: "LXC016" }] },
        #{ vendor: "Philips", model: "929003674601", description: "Hue Festavia gradient light string 500", fingerprint: [#{ model_id: "LXC017" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
