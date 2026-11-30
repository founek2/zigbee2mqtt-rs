// Tuya TS0222_light — Light sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0222_light").

device(#{
    fingerprint: [
        #{ model_id: "TS0222", manufacturer_name: "_TZ3000_8uxxzz4b" },
        #{ model_id: "TS0222", manufacturer_name: "_TZ3000_9kbbfeho" },
        #{ model_id: "TS0222", manufacturer_name: "_TZ3000_l6rsaipj" },
    ],
    model: "TS0222_light",
    vendor: "Tuya",
    description: "Light sensor",
    white_label: [
        #{ vendor: "Moes", model: "ZSS-QT-LS-C", description: "Light sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_9kbbfeho" }] },
    ],

    exposes: [
        e::battery(),
    ],

    from_zigbee: [fz::battery()],

    extend: [
        illuminance(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
