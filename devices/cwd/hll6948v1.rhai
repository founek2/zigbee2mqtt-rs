// CWD HLL6948V1 — Collingwood H2 pro
// Port of the zigbee-herdsman-converters definition (src/devices/cwd.ts, "HLL6948V1").

device(#{
    zigbee_model: ["ZBT-CCTLight-D0001"],
    model: "HLL6948V1",
    vendor: "CWD",
    description: "Collingwood H2 pro",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
