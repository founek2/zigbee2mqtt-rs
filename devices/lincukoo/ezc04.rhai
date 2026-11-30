// Lincukoo EZC04 — Smart air quality monitor (CO2)
// Port of the zigbee-herdsman-converters definition (src/devices/lincukoo.ts, "EZC04").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_isvlaage" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_isvlaage" },
    ],
    model: "EZC04",
    vendor: "Lincukoo",
    description: "Smart air quality monitor (CO2)",

    exposes: [
        e::co2(),
        e::temperature(),
        e::humidity(),
        e::enum_("temperature_unit_convert", access::STATE_SET, ["celsius", "fahrenheit"]).with_description("Current display unit"),
        e::numeric("co2_alarm_value", access::STATE_SET).with_unit("ppm").with_description("CO2 alarm value").with_value_min(1000).with_value_max(10000).with_value_step(100),
        e::enum_("alarm_ringtone", access::STATE_SET, ["ringtone_0", "ringtone_1", "ringtone_2", "ringtone_3"]).with_description("alarm_ringtone"),
        e::enum_("co2_state", access::STATE, ["alarm", "normal"]).with_description("CO2 alarm status"),
        e::enum_("reset_co2", access::STATE_SET, ["reset_co2"]).with_description("reset the CO2"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "co2_state", #{ lookup: #{ "alarm": 0, "normal": 1 } }],
            [2, "co2", "raw"],
            [6, "alarm_ringtone", #{ lookup: #{ "ringtone_0": tuya::enum_(0), "ringtone_1": tuya::enum_(1), "ringtone_2": tuya::enum_(2), "ringtone_3": tuya::enum_(3) } }],
            [18, "temperature", "divideBy10"],
            [19, "humidity", "raw"],
            [26, "co2_alarm_value", "raw"],
            [31, "temperature_unit_convert", #{ lookup: #{ "celsius": tuya::enum_(0), "fahrenheit": tuya::enum_(1) } }],
            [101, "reset_co2", #{ lookup: #{ "reset_co2": tuya::enum_(0) } }],
        ]),
    ],
});
