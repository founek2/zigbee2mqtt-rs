// EGLO 900024/12253 — RGB light
// Port of the zigbee-herdsman-converters definition (src/devices/eglo.ts, "900024/12253").

device(#{
    zigbee_model: ["EGLO_ZM_RGB_TW"],
    model: "900024/12253",
    vendor: "EGLO",
    description: "RGB light",
    white_label: [
        #{ vendor: "EGLO", model: "900878", description: "ANDREAS-Z pendant light" },
    ],

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: #{ modes: ["xy", "hs"] } }),
        identify(),
    ],
});
