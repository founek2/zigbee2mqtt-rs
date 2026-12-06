// YSRSAI YSR-MINI-01_wwcw — Zigbee LED controller (WW/CW)
// Port of the zigbee-herdsman-converters definition (src/devices/ysrsai.ts, "YSR-MINI-01_wwcw").

device(#{
    zigbee_model: ["ZB-CT01"],
    model: "YSR-MINI-01_wwcw",
    vendor: "YSRSAI",
    description: "Zigbee LED controller (WW/CW)",

    extend: [
        tuya::light(#{ color_temp: #{ range: [153, 500] } }),
    ],

    configure: [
        zcl::save_attributes("lightingColorCtrl", #{ colorCapabilities: 16 }, #{ endpoint: 1 }),
    ],
});
