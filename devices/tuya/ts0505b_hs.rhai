// Tuya TS0505B_hs — Smart LED bulb (RGBCW)
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0505B_hs").

device(#{
    fingerprint: [
        #{ model_id: "TS0505B", manufacturer_name: "_TZ3210_ffuna0nr" },
    ],
    model: "TS0505B_hs",
    vendor: "Tuya",
    description: "Smart LED bulb (RGBCW)",

    extend: [
        tuya::light(#{ color_temp: #{ range: [153, 500] }, color: #{ modes: ["hs"] } }),
    ],
});
