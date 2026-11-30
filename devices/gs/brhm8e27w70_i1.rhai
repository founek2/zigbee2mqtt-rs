// GS BRHM8E27W70-I1 — Smart color light bulb
// Port of the zigbee-herdsman-converters definition (src/devices/gs.ts, "BRHM8E27W70-I1").

device(#{
    zigbee_model: ["BRHM8E27W70-I1"],
    model: "BRHM8E27W70-I1",
    vendor: "GS",
    description: "Smart color light bulb",

    extend: [
        light(#{ color_temp: #{  }, color: true }),
        identify(),
    ],
});
