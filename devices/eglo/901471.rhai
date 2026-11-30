// EGLO 901471 — ROVITO-Z ceiling light (separated CCT panel and RGB ring)
// Port of the zigbee-herdsman-converters definition (src/devices/eglo.ts, "901471").

device(#{
    zigbee_model: ["EBF-RGB-ZMB-CLB"],
    model: "901471",
    vendor: "EGLO",
    description: "ROVITO-Z ceiling light (separated CCT panel and RGB ring)",
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["white", 1], ["rgb", 3]] }),
        light(#{ endpoint_names: ["white"], color_temp: #{ range: [153, 370] } }),
        light(#{ endpoint_names: ["rgb"], color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
        commands_on_off(),
        commands_level_ctrl(),
        commands_color_ctrl(),
    ],
});
