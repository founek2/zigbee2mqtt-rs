// YSRSAI YSR-MINI-01_rgbcct — Zigbee LED controller (RGB+CCT)
// Port of the zigbee-herdsman-converters definition (src/devices/ysrsai.ts, "YSR-MINI-01_rgbcct").

device(#{
    zigbee_model: ["ZB-CL03", "FB56-ZCW20FB1.2"],
    fingerprint: [
        #{ model_id: "ZB-CL01", manufacturer_name: "YSRSAI" },
        #{ model_id: "TS0503B", manufacturer_name: "_TZ3210_f0byevky" },
    ],
    model: "YSR-MINI-01_rgbcct",
    vendor: "YSRSAI",
    description: "Zigbee LED controller (RGB+CCT)",

    extend: [
        tuya::light(#{ color_temp: #{ range: [160, 370] }, color: true }),
    ],
});
