// Leedarson ZBT-CCTLight-GLS0904 — LED E27 tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/leedarson.ts, "ZBT-CCTLight-GLS0904").

device(#{
    zigbee_model: ["ZBT-CCTLight-GLS0904"],
    model: "ZBT-CCTLight-GLS0904",
    vendor: "Leedarson",
    description: "LED E27 tunable white",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
