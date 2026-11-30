// Leedarson ZBT-CCTLight-Candle0904 — LED E14 tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/leedarson.ts, "ZBT-CCTLight-Candle0904").

device(#{
    zigbee_model: ["ZBT-CCTLight-Candle0904"],
    model: "ZBT-CCTLight-Candle0904",
    vendor: "Leedarson",
    description: "LED E14 tunable white",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
