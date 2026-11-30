// EGLO 98847 — FUEVA-Z ceiling light IP44
// Port of the zigbee-herdsman-converters definition (src/devices/eglo.ts, "98847").

device(#{
    zigbee_model: ["EGLO_ZM_TW_CLP"],
    model: "98847",
    vendor: "EGLO",
    description: "FUEVA-Z ceiling light IP44",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
