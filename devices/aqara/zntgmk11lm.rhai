// Aqara ZNTGMK11LM — Smart RGBW light controller
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.light.rgbac1").
// m.light colorTemp {range: undefined}: the default range.

device(#{
    zigbee_model: ["lumi.light.rgbac1"],
    model: "ZNTGMK11LM",
    vendor: "Aqara",
    description: "Smart RGBW light controller",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [150, 500] }, color: #{ modes: ["xy", "hs"] } }),
        lumi::zigbee_ota(),
    ],
});
