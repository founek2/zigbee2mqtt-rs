// LifeControl MCLH-02 — Smart light bulb
// Port of the zigbee-herdsman-converters definition (src/devices/lifecontrol.ts, "MCLH-02").

device(#{
    zigbee_model: ["vivi ZLight"],
    model: "MCLH-02",
    vendor: "LifeControl",
    description: "Smart light bulb",

    extend: [
        light(#{ color_temp: #{ range: [167, 333] }, color: true }),
    ],
});
