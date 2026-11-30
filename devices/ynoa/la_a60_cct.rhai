// Ynoa LA-A60-CCT — Smart LED E27 CCT A60
// Port of the zigbee-herdsman-converters definition (src/devices/ynoa.ts, "LA-A60-CCT").

device(#{
    zigbee_model: ["ZBT-CCTLight-A0001"],
    model: "LA-A60-CCT",
    vendor: "Ynoa",
    description: "Smart LED E27 CCT A60",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
