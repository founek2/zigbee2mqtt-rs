// Linkind ZL13100314 — Ceiling light 28W, 3000 lm, Ø40CM CCT
// Port of the zigbee-herdsman-converters definition (src/devices/linkind.ts, "ZL13100314").

device(#{
    zigbee_model: ["ZBT-CCTLight-D115"],
    model: "ZL13100314",
    vendor: "Linkind",
    description: "Ceiling light 28W, 3000 lm, Ø40CM CCT",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
