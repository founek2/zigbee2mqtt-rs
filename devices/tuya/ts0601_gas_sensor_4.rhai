// Tuya TS0601_gas_sensor_4 — Gas sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_gas_sensor_4").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_mby4kbtq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_mby4kbtq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_uo8qcagc" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_uo8qcagc" },
    ],
    model: "TS0601_gas_sensor_4",
    vendor: "Tuya",
    description: "Gas sensor",

    exposes: [
        e::gas(),
        e::numeric("gas_value", access::STATE).with_unit("LEL").with_description("Measured gas concentration"),
        e::binary("preheat", access::STATE, true, false).with_description("Indicates sensor preheat is active"),
        e::binary("fault_alarm", access::STATE, true, false).with_description("Indicates whether a fault was detected"),
        e::binary("alarm_switch", access::STATE_SET, true, false),
        e::binary("silence", access::STATE_SET, true, false).with_description("Silence the alarm"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "gas", "trueFalse0"],
            [2, "gas_value", "divideBy10"],
            [10, "preheat", "raw"],
            [11, "fault_alarm", "trueFalse1"],
            [13, "alarm_switch", "raw"],
            [16, "silence", "raw"],
        ]),
    ],
});
