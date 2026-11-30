// Lincukoo SZT04 — Temperature and humidity sensor with clock
// Port of the zigbee-herdsman-converters definition (src/devices/lincukoo.ts, "SZT04").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_rs62zxk8" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_4dosadbh" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_mpzuabwk" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_rs62zxk8" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_4dosadbh" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_mpzuabwk" },
    ],
    model: "SZT04",
    vendor: "Lincukoo",
    description: "Temperature and humidity sensor with clock",

    exposes: [
        e::temperature(),
        e::humidity(),
        e::battery(),
        e::enum_("temperature_unit_convert", access::STATE_SET, ["celsius", "fahrenheit"]).with_description("Current display unit"),
        e::enum_("temperature_alarm", access::STATE, ["canceled", "lower_alarm", "upper_alarm"]).with_description("Temperature alarm status"),
        e::numeric("max_temperature", access::STATE_SET).with_unit("°C").with_description("Alarm temperature max").with_value_min(-20).with_value_max(60),
        e::numeric("min_temperature", access::STATE_SET).with_unit("°C").with_description("Alarm temperature min").with_value_min(-20).with_value_max(60),
        e::numeric("temperature_sensitivity", access::STATE_SET).with_unit("°C").with_description("Temperature sensitivity").with_value_min(0.3).with_value_max(5).with_value_step(0.1),
        e::enum_("humidity_alarm", access::STATE, ["canceled", "lower_alarm", "upper_alarm"]).with_description("Humidity alarm status"),
        e::numeric("max_humidity", access::STATE_SET).with_unit("%").with_description("Alarm humidity max").with_value_min(0).with_value_max(100),
        e::numeric("min_humidity", access::STATE_SET).with_unit("%").with_description("Alarm humidity min").with_value_min(0).with_value_max(100),
        e::numeric("humidity_sensitivity", access::STATE_SET).with_unit("%").with_description("Humidity sensitivity").with_value_min(1).with_value_max(100).with_value_step(1),
    ],

    extend: [
        tuya::base(#{ force_time_updates: true, time_start: "1970" }),
        tuya::datapoints([
            [1, "temperature", "divideBy10"],
            [2, "humidity", "raw"],
            [4, "battery", "raw"],
            [9, "temperature_unit_convert", #{ lookup: #{ "celsius": tuya::enum_(0), "fahrenheit": tuya::enum_(1) } }],
            [14, "temperature_alarm", #{ lookup: #{ "canceled": tuya::enum_(0), "lower_alarm": tuya::enum_(1), "upper_alarm": tuya::enum_(2) } }],
            [10, "max_temperature", "divideBy10"],
            [11, "min_temperature", "divideBy10"],
            [19, "temperature_sensitivity", "divideBy10"],
            [15, "humidity_alarm", #{ lookup: #{ "canceled": tuya::enum_(0), "lower_alarm": tuya::enum_(1), "upper_alarm": tuya::enum_(2) } }],
            [12, "max_humidity", "raw"],
            [13, "min_humidity", "raw"],
            [20, "humidity_sensitivity", "raw"],
        ]),
    ],
});
