// TERNCY CL001 — Beevon ceiling light
// Port of the zigbee-herdsman-converters definition (src/devices/terncy.ts, "CL001").

device(#{
    zigbee_model: ["CL001"],
    model: "CL001",
    vendor: "TERNCY",
    description: "Beevon ceiling light",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [50, 500] }, power_on_behavior: false, effect: false }),
    ],
});
