// HOBEIAN ZG-102ZM — Vibration sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-102ZM").

device(#{
    zigbee_model: ["ZG-102ZM", "AY02SZ"],
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_wzk0x7fq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_jfw0a4aa" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_yjryxpot" },
    ],
    model: "ZG-102ZM",
    vendor: "HOBEIAN",
    description: "Vibration sensor",
    white_label: [
        #{ vendor: "AOYAN", model: "AY02SZ", description: "Vibration sensor", fingerprint: [#{ model_id: "AY02SZ", manufacturer_name: "AOYAN" }, #{ manufacturer_name: "AOYAN" }] },
    ],

    exposes: [
        e::binary("vibration", access::STATE, true, false).with_description("Indicates whether the device detected vibration"),
        e::contact(),
        e::battery(),
        e::numeric("sensitivity", access::STATE_SET).with_description("The larger the value, the more sensitive it is (refresh and update only while active)").with_value_min(1).with_value_max(50).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "vibration", "trueFalse1"],
            [101, "contact", "inverse"],
            [4, "battery", "raw"],
            [6, "sensitivity", "raw"],
        ]),
    ],
});
