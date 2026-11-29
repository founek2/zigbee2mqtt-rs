// Tuya TS0505 —  GU10 zbeacon Zigbee LED bulb
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0505").

device(#{
    zigbee_model: ["TS0505"],
    model: "TS0505",
    vendor: "Tuya",
    description: " GU10 zbeacon Zigbee LED bulb",

    extend: [
        light(#{ color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
