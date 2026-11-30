// Feibit FZCWF2LW-BW — Smart LED Retrofit Light
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "FZCWF2LW-BW").

device(#{
    zigbee_model: ["FZT56-ZCW2LBW1.2"],
    model: "FZCWF2LW-BW",
    vendor: "Feibit",
    description: "Smart LED Retrofit Light",

    extend: [
        identify(),
        light(#{ color_temp: #{ range: [153, 370] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
