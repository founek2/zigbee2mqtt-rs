// ROBB ROB_200-060-0 — Zigbee LED driver
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-060-0").

device(#{
    zigbee_model: ["ROB_200-060-0"],
    model: "ROB_200-060-0",
    vendor: "ROBB",
    description: "Zigbee LED driver",

    extend: [
        light(#{ color_temp: #{ range: [160, 450] }, color: true }),
    ],
});
