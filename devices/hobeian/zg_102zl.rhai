// HOBEIAN ZG-102ZL — Luminance door sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-102ZL").

device(#{
    zigbee_model: ["ZG-102ZL"],
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_pay2byax" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ijey4q29" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ykglasuj" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_kf2hbko4" },
    ],
    model: "ZG-102ZL",
    vendor: "HOBEIAN",
    description: "Luminance door sensor",

    exposes: [
        e::contact(),
        e::illuminance(),
        e::battery(),
        e::numeric("illuminance_interval", access::STATE_SET).with_unit("minutes").with_description("Brightness acquisition interval (refresh and update only while active)").with_value_min(1).with_value_max(720).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "contact", "inverse"],
            [101, "illuminance", "raw"],
            [2, "battery", "raw"],
            [102, "illuminance_interval", "raw"],
        ]),
    ],
});
