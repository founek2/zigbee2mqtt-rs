// Lincukoo EZCP04 — Smart air quality monitor (CO2+PM2.5)
// Port of the zigbee-herdsman-converters definition (src/devices/lincukoo.ts, "EZCP04").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_fpwtjlfh" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_fpwtjlfh" },
    ],
    model: "EZCP04",
    vendor: "Lincukoo",
    description: "Smart air quality monitor (CO2+PM2.5)",

    exposes: [
        e::co2(),
        e::numeric("pm25", access::STATE).with_label("PM25").with_unit("µg/m³").with_description("Measured PM2.5 (particulate matter) concentration"),
        e::temperature(),
        e::humidity(),
        e::enum_("temperature_unit_convert", access::STATE_SET, ["celsius", "fahrenheit"]).with_description("Current display unit"),
        e::numeric("co2_alarm_value", access::STATE_SET).with_unit("ppm").with_description("CO2 alarm value").with_value_min(1000).with_value_max(10000).with_value_step(100),
        e::numeric("pm25_alarm_value", access::STATE_SET).with_unit("ug/m3").with_description("PM2.5 alarm value").with_value_min(10).with_value_max(1000).with_value_step(10),
        e::enum_("alarm_ringtone", access::STATE_SET, ["mute", "ringtone_1", "ringtone_2", "ringtone_3"]).with_description("alarm_ringtone"),
        e::enum_("alarm_state", access::STATE, ["normal", "alarm_co2", "alarm_pm25"]).with_description("alarm status"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "alarm_state", #{ lookup: #{ "normal": 0, "alarm_co2": 1, "alarm_pm25": 2 } }],
            [2, "co2", "raw"],
            [6, "alarm_ringtone", #{ lookup: #{ "mute": tuya::enum_(0), "ringtone_1": tuya::enum_(1), "ringtone_2": tuya::enum_(2), "ringtone_3": tuya::enum_(3) } }],
            [18, "temperature", "divideBy10"],
            [19, "humidity", "raw"],
            [26, "co2_alarm_value", "raw"],
            [31, "temperature_unit_convert", #{ lookup: #{ "celsius": tuya::enum_(0), "fahrenheit": tuya::enum_(1) } }],
            [20, "pm25", "raw"],
            [101, "pm25_alarm_value", "raw"],
        ]),
    ],
});
