// Tuya TS0011 — Smart light switch - 1 gang
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0011").

device(#{
    zigbee_model: ["TS0011", "ZG-302Z1"],
    fingerprint: [
        #{ model_id: "TS0011", manufacturer_name: "_TZ3000_l8fsgo6p" },
    ],
    model: "TS0011",
    vendor: "Tuya",
    description: "Smart light switch - 1 gang",
    white_label: [
        #{ vendor: "Vrey", model: "VR-X712U-0013" },
        #{ vendor: "TUYATEC", model: "GDKES-01TZXD" },
        #{ vendor: "Lonsonho", model: "QS-Zigbee-S05-L", description: "1 gang smart switch module without neutral wire" },
        #{ vendor: "Mercator Ikuü", model: "SSW01" },
        #{ vendor: "Nous", model: "LZ3", description: "Smart water/gas valve", fingerprint: [#{ manufacturer_name: "_TZ3000_abjodzas" }] },
    ],

    extend: [
        tuya::base(),
        tuya::on_off(#{ backlight_mode_off_normal_inverted: true }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
