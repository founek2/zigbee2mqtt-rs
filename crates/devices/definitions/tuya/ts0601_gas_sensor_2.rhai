// Tuya TS0601_gas_sensor_2 — Gas sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_gas_sensor_2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_yojqa8xn" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_zougpkpy" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_chbyv06x" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_yojqa8xn" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_chbyv06x" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_chbyv06x" },
    ],
    model: "TS0601_gas_sensor_2",
    vendor: "Tuya",
    description: "Gas sensor",
    white_label: [
        #{ vendor: "DYGSM", model: "DY-RQ500A", description: "Gas sensor", fingerprint: [#{ manufacturer_name: "_TZE204_zougpkpy" }, #{ manufacturer_name: "_TZE204_chbyv06x" }, #{ manufacturer_name: "_TZE284_chbyv06x" }, #{ manufacturer_name: "_TZE28C1000000_chbyv06x" }] },
    ],

    exposes: [
        e::gas(),
        tuya::exposes::gas_value().with_unit("LEL"),
        tuya::exposes::self_test(),
        tuya::exposes::self_test_result(),
        tuya::exposes::silence(),
        e::enum_("alarm_ringtone", access::STATE_SET, ["melody_1", "melody_2", "melody_3", "melody_4", "melody_5"]).with_description("Ringtone of the alarm"),
        e::numeric("alarm_time", access::STATE_SET).with_unit("s").with_description("Alarm time").with_value_min(1).with_value_max(180).with_value_step(1),
        e::binary("preheat", access::STATE, true, false).with_description("Indicates sensor preheat is active"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "gas", "trueFalseEnum0"],
            [2, "gas_value", "divideBy10"],
            [6, "alarm_ringtone", #{ lookup: #{ "melody_1": tuya::enum_(0), "melody_2": tuya::enum_(1), "melody_3": tuya::enum_(2), "melody_4": tuya::enum_(3), "melody_5": tuya::enum_(4) } }],
            [7, "alarm_time", "raw"],
            [8, "self_test", "raw"],
            [9, "self_test_result", "selfTestResult"],
            [10, "preheat", "raw"],
            [13, (), ()],
            [16, "silence", "raw"],
        ]),
    ],
});
