// HOBEIAN ZG-227ZP — Temperature(NTC) & humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-227ZP").

device(#{
    zigbee_model: ["ZG-227ZP", "ZG-227ZH"],
    model: "ZG-227ZP",
    vendor: "HOBEIAN",
    description: "Temperature(NTC) & humidity sensor",

    exposes: [
        e::numeric("ntc_temperature", access::STATE).with_unit("°C").with_description("External NTC temperature,if <-40°C,no installed sensor"),
        e::temperature(),
        e::humidity(),
        e::enum_("ntc_alarm", access::STATE, ["loweralarm", "upperalarm", "cancel"]).with_description("NTC temperature alarm"),
        e::numeric("ntc_temperature_calibration", access::STATE_SET).with_unit("°C").with_description("NTC temperature calibration").with_value_min(-5).with_value_max(5).with_value_step(0.1),
        e::enum_("temperature_unit", access::STATE_SET, ["celsius", "fahrenheit"]).with_description("Temperature unit"),
        e::numeric("temperature_calibration", access::STATE_SET).with_unit("°C").with_description("Temperature calibration").with_value_min(-2).with_value_max(2).with_value_step(0.1),
        e::numeric("humidity_calibration", access::STATE_SET).with_unit("%").with_description("Humidity calibration").with_value_min(-30).with_value_max(30).with_value_step(1),
        e::numeric("temperature_sampling", access::STATE_SET).with_unit("s").with_description("Air temperature and humidity sampling").with_value_min(5).with_value_max(3600).with_value_step(1),
        e::numeric("ntc_high_temp_alarm_threshold", access::STATE_SET).with_unit("°C").with_description("NTC high temp alarm threshold").with_value_min(-40).with_value_max(130).with_value_step(0.1),
        e::numeric("ntc_low_temp_alarm_threshold", access::STATE_SET).with_unit("°C").with_description("NTC high temp alarm threshold").with_value_min(-40).with_value_max(130).with_value_step(0.1),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "temperature", "divideBy10"],
            [2, "humidity", "raw"],
            [9, "temperature_unit", "temperatureUnit"],
            [4, "battery", "raw"],
            [6, "temperature_sampling", "raw"],
            [23, "temperature_calibration", "divideBy10"],
            [24, "humidity_calibration", "raw"],
            [104, "ntc_temperature_calibration", "divideBy10"],
            [10, "ntc_high_temp_alarm_threshold", "divideBy10"],
            [11, "ntc_low_temp_alarm_threshold", "divideBy10"],
            [14, "ntc_alarm", #{ lookup: #{ "loweralarm": tuya::enum_(0), "upperalarm": tuya::enum_(1), "cancel": tuya::enum_(2) } }],
            [105, "ntc_temperature", "divideBy10"],
        ]),
    ],
});
