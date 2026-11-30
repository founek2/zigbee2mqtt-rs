// Namron 3308431 — Luna ceiling light
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "3308431").

device(#{
    zigbee_model: ["3308431"],
    model: "3308431",
    vendor: "Namron",
    description: "Luna ceiling light",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
