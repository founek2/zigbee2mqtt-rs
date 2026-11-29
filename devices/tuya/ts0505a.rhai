// Tuya TS0505A — RGB+CCT light controller
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0505A").

device(#{
    zigbee_model: ["TS0505A"],
    model: "TS0505A",
    vendor: "Tuya",
    description: "RGB+CCT light controller",
    white_label: [
        #{ vendor: "Lidl", model: "HG06106B", description: "Livarno Lux E14 candle RGB", fingerprint: [#{ manufacturer_name: "_TZ3000_odygigth" }] },
        #{ vendor: "Lidl", model: "HG06106A", description: "Livarno Lux GU10 spot RGB", fingerprint: [#{ manufacturer_name: "_TZ3000_kdpxju99" }] },
        #{ vendor: "Lidl", model: "HG06106C", description: "Livarno Lux E27 bulb RGB", fingerprint: [#{ manufacturer_name: "_TZ3000_dbou1ap4" }] },
        #{ vendor: "Lidl", model: "14148906L", description: "Livarno Lux mood light RGB+CCT", fingerprint: [#{ manufacturer_name: "_TZ3000_9cpuaca6" }] },
        #{ vendor: "Lidl", model: "14149505L/14149506L_1", description: "Livarno Lux light bar RGB+CCT (black/white)", fingerprint: [#{ manufacturer_name: "_TZ3000_gek6snaj" }] },
        #{ vendor: "Mycket", model: "MS-SP-LE27WRGB", description: "E27 RGBW bulb", fingerprint: [#{ manufacturer_name: "_TZ3000_evag0pvn" }] },
        #{ vendor: "Lidl", model: "HG06104A", description: "Livarno Home RGB+CCT LED light strip 2m", fingerprint: [#{ manufacturer_name: "_TZ3000_riwp3k79" }, #{ manufacturer_name: "_TZ3000_riwp3k79" }] },
    ],

    extend: [
        tuya::light(#{ color_temp: #{  }, color: true }),
    ],

    configure: [
        zcl::save_attributes("lightingColorCtrl", #{ colorCapabilities: 29 }, #{ endpoint: 1 }),
    ],
});
