// Lincukoo E04CF-Z10T — Smart gas and CO sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lincukoo.ts, "E04CF-Z10T").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_ra9zfiwr" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_ra9zfiwr" },
    ],
    model: "E04CF-Z10T",
    vendor: "Lincukoo",
    description: "Smart gas and CO sensor",

    exposes: [
        e::numeric("gas", access::STATE).with_unit("%LEL").with_description("Current Gas Value").with_value_min(0).with_value_max(20),
        e::numeric("co", access::STATE).with_label("CO").with_unit("ppm").with_description("The measured CO (carbon monoxide) value"),
        e::numeric("set_max_gas_alarm", access::STATE_SET).with_unit("%LEL").with_description("Gas alarm value").with_value_min(0.1).with_value_max(20).with_value_step(0.1),
        e::numeric("set_max_co_alarm", access::STATE_SET).with_unit("ppm").with_description("CO alarm value").with_value_min(10).with_value_max(1000).with_value_step(10),
        e::enum_("gas_sensor_state", access::STATE, ["normal", "alarm"]).with_description("Gas alarm status"),
        e::enum_("co_state", access::STATE, ["normal", "alarm"]).with_description("CO alarm status"),
        e::binary("self_checking", access::STATE_SET, "ON", "OFF").with_description("self checking"),
        e::enum_("checking_result", access::STATE, ["checking", "check_success", "check_failure", "others"]).with_description("checking result"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "gas_sensor_state", #{ lookup: #{ "normal": 0, "alarm": 1 } }],
            [2, "gas", "divideBy1000"],
            [8, "self_checking", "onOff"],
            [9, "checking_result", #{ lookup: #{ "checking": tuya::enum_(0), "check_success": tuya::enum_(1), "check_failure": tuya::enum_(2), "others": tuya::enum_(3) } }],
            [18, "co_state", #{ lookup: #{ "normal": 0, "alarm": 1 } }],
            [19, "co", "raw"],
            [101, "set_max_gas_alarm", "divideBy1000"],
            [102, "set_max_co_alarm", "raw"],
        ]),
    ],
});
