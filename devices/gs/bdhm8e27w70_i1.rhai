// GS BDHM8E27W70-I1 — Smart light bulb
// Port of the zigbee-herdsman-converters definition (src/devices/gs.ts, "BDHM8E27W70-I1").

device(#{
    zigbee_model: ["BDHM8E27W70-I1"],
    model: "BDHM8E27W70-I1",
    vendor: "GS",
    description: "Smart light bulb",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
        identify(),
    ],
});
