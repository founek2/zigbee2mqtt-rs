// TCI 676-00301024955Z — Dash L DC Volare
// Port of the zigbee-herdsman-converters definition (src/devices/tci.ts, "676-00301024955Z").

device(#{
    zigbee_model: ["VOLARE ZB3\u0000\u0000\u0000\u0000\u0000\u0000\u0000"],
    model: "676-00301024955Z",
    vendor: "TCI",
    description: "Dash L DC Volare",

    extend: [
        light(),
    ],
});
