// Tuya TS0502A — Light controller
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0502A").

device(#{
    zigbee_model: ["TS0502A"],
    model: "TS0502A",
    vendor: "Tuya",
    description: "Light controller",
    white_label: [
        #{ vendor: "Lidl", model: "HG06492B/HG08130B", description: "Livarno Home E14 candle CCT", fingerprint: [#{ manufacturer_name: "_TZ3000_oborybow" }] },
        #{ vendor: "Lidl", model: "HG06492A/HG08130A", description: "Livarno Lux GU10 spot CCT", fingerprint: [#{ manufacturer_name: "_TZ3000_el5kt5im" }] },
        #{ vendor: "Lidl", model: "HG06492C/HG08130C/HG09154C", description: "Livarno Lux E27 bulb CCT", fingerprint: [#{ manufacturer_name: "_TZ3000_49qchf10" }] },
        #{ vendor: "Lidl", model: "14147206L", description: "Livarno Lux ceiling light", fingerprint: [#{ manufacturer_name: "_TZ3000_rylaozuc" }, #{ manufacturer_name: "_TZ3000_5fkufhn1" }] },
        #{ vendor: "Lidl", model: "14153905L", description: "Livarno Home LED floor lamp", fingerprint: [#{ manufacturer_name: "_TZ3000_8uaoilu9" }] },
    ],

    extend: [
        tuya::light(#{ color_temp: #{ range: [153, 500] } }),
    ],

    configure: [
        zcl::save_attributes("lightingColorCtrl", #{ colorCapabilities: 16 }, #{ endpoint: 1 }),
    ],
});
