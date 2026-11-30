// EGLO 300686 — MASSIGNANO-Z ceiling light
// Port of the zigbee-herdsman-converters definition (src/devices/eglo.ts, "300686").

device(#{
    zigbee_model: ["EZMB-RGB-TW-CLB"],
    model: "300686",
    vendor: "EGLO",
    description: "MASSIGNANO-Z ceiling light",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
        commands_on_off(),
        commands_level_ctrl(),
        commands_color_ctrl(),
    ],
});
