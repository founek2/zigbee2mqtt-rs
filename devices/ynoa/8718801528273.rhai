// Ynoa 8718801528273 — Smart LED GU10 CCT
// Port of the zigbee-herdsman-converters definition (src/devices/ynoa.ts, "8718801528273").

device(#{
    zigbee_model: ["ZBT-CCTLight-GU100001"],
    model: "8718801528273",
    vendor: "Ynoa",
    description: "Smart LED GU10 CCT",

    extend: [
        light(#{ color_temp: #{ range: [153, 454] } }),
    ],
});
