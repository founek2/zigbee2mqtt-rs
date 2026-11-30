// Lidl 14153806L — Livarno smart LED ceiling light
// Port of the zigbee-herdsman-converters definition (src/devices/lidl.ts, "14153806L").

device(#{
    fingerprint: [
        #{ model_id: "TS0504B", manufacturer_name: "_TZ3210_sroezl0s" },
    ],
    model: "14153806L",
    vendor: "Lidl",
    description: "Livarno smart LED ceiling light",

    extend: [
        tuya::light(#{ color_temp: #{ range: [153, 500] }, color: true }),
    ],

    configure: [
        zcl::save_attributes("lightingColorCtrl", #{ colorCapabilities: 29 }, #{ endpoint: 1 }),
    ],
});
