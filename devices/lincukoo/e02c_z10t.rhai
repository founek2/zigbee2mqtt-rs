// Lincukoo E02C-Z10T — Smart air quality monitor (CO2)
// Port of the zigbee-herdsman-converters definition (src/devices/lincukoo.ts, "E02C-Z10T").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_hyt4iucb" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_hyt4iucb" },
    ],
    model: "E02C-Z10T",
    vendor: "Lincukoo",
    description: "Smart air quality monitor (CO2)",

    exposes: [
        e::temperature(),
        e::humidity(),
        e::co2(),
        e::battery(),
        e::enum_("temperature_unit_convert", access::STATE_SET, ["celsius", "fahrenheit"]).with_description("Current display unit"),
        e::binary("alarm_switch", access::STATE_SET, "ON", "OFF").with_description("alarm switch"),
        e::enum_("charge_status", access::STATE, ["none", "charging"]).with_description("usb charging status"),
        e::enum_("reset_co2", access::STATE_SET, ["reset_co2"]).with_description("reset the CO2"),
        e::enum_("screen_sleep", access::STATE_SET, ["after_30s", "after_1minute", "after_2minutes", "after_5minutes", "after_10minutes", "never_sleep"]).with_description("Humidity alarm status"),
        e::numeric("co2_alarm_value", access::STATE_SET).with_unit("ppm").with_description("CO2 alarm value").with_value_min(1000).with_value_max(10000).with_value_step(100),
        e::binary("co2_alarm", access::STATE, "ON", "OFF").with_description("CO2 alarm"),
    ],

    extend: [
        tuya::base(#{ force_time_updates: true, time_start: "1970" }),
        tuya::datapoints([
            [2, "temperature", "divideBy10"],
            [3, "humidity", "raw"],
            [4, "co2", "raw"],
            [22, "battery", "raw"],
            [102, "temperature_unit_convert", #{ lookup: #{ "celsius": tuya::enum_(0), "fahrenheit": tuya::enum_(1) } }],
            [101, "alarm_switch", "onOff"],
            [103, "charge_status", #{ lookup: #{ "none": 0, "charging": 1 } }],
            [104, "reset_co2", #{ lookup: #{ "reset_co2": tuya::enum_(0) } }],
            [105, "screen_sleep", #{ lookup: #{ "after_30s": tuya::enum_(0), "after_1minute": tuya::enum_(1), "after_2minutes": tuya::enum_(2), "after_5minutes": tuya::enum_(3), "after_10minutes": tuya::enum_(4), "never_sleep": tuya::enum_(5) } }],
            [106, "co2_alarm_value", "raw"],
            [107, "co2_alarm", "onOff"],
        ]),
    ],
});
