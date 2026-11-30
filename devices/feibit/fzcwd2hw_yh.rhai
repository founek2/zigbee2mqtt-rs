// Feibit FZCWD2HW-YH — Smart LED Recessed Light
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "FZCWD2HW-YH").

device(#{
    zigbee_model: ["FZT56-ZCW2HYH1.3"],
    model: "FZCWD2HW-YH",
    vendor: "Feibit",
    description: "Smart LED Recessed Light",

    extend: [
        identify(),
        light(#{ color_temp: #{ range: [153, 370] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
