// SLV 1005314 — QPAR111 GU10 tunable smart
// Port of the zigbee-herdsman-converters definition (src/devices/slv.ts, "1005314").

device(#{
    zigbee_model: ["1005314"],
    model: "1005314",
    vendor: "SLV",
    description: "QPAR111 GU10 tunable smart",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
