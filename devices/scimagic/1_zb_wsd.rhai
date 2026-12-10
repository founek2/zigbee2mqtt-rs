// Scimagic 1-ZB-WSD — Smart temperature and humidity switch (thermostat/hygrostat)
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "1-ZB-WSD").

device(#{
    fingerprint: [
        #{ model_id: "TS0001", manufacturer_name: "_TZE21C_dohbhb5k" },
        #{ model_id: "TS0001", manufacturer_name: "_TZE21C_i2ij4rb3" },
    ],
    model: "1-ZB-WSD",
    vendor: "Scimagic",
    description: "Smart temperature and humidity switch (thermostat/hygrostat)",

    exposes: |device, options| {
        let exposes = [
            e::switch_(),
            e::temperature(),
        ];
        if device.manufacturer_name == "_TZE21C_i2ij4rb3" {
            exposes += [
                e::humidity(),
                e::numeric("temperature_calibration", access::STATE_SET).with_unit("°C").with_description("Temperature calibration").with_value_min(-10).with_value_max(10).with_value_step(0.5),
                e::numeric("humidity_calibration", access::STATE_SET).with_unit("%").with_description("Humidity calibration").with_value_min(-9).with_value_max(9).with_value_step(1),
                e::binary("auto_work", access::STATE_SET, "ON", "OFF").with_description("Auto work mode"),
                e::numeric("temperature_target", access::STATE_SET).with_unit("°C").with_description("Temperature target").with_value_min(-100).with_value_max(100).with_value_step(0.5),
                e::numeric("temperature_range", access::STATE_SET).with_unit("°C").with_description("Keep the temperature in a range").with_value_min(1).with_value_max(10).with_value_step(0.1),
                e::numeric("humidity_range", access::STATE_SET).with_unit("%").with_description("Humidity range / hysteresis").with_value_min(1).with_value_max(10).with_value_step(1),
                e::numeric("humidity_target", access::STATE_SET).with_unit("%").with_description("Target humidity").with_value_min(1).with_value_max(99).with_value_step(1),
                e::enum_("mode", access::STATE_SET, ["heating", "dehumidify", "cooling", "wet"]).with_description("Work mode"),
            ];
        } else {
            exposes += [
                e::numeric("temperature_calibration", access::STATE_SET).with_unit("°C").with_description("Temperature calibration").with_value_min(-10).with_value_max(10).with_value_step(0.5),
                e::binary("auto_work", access::STATE_SET, "ON", "OFF").with_description("Auto work mode"),
                e::numeric("temperature_target", access::STATE_SET).with_unit("°C").with_description("Temperature target").with_value_min(-100).with_value_max(100).with_value_step(0.5),
                e::numeric("temperature_range", access::STATE_SET).with_unit("°C").with_description("Keep the temperature in a range").with_value_min(1).with_value_max(10).with_value_step(0.1),
                e::enum_("mode", access::STATE_SET, ["heating", "cooling"]).with_description("Work mode"),
            ];
        }
        exposes += [
            e::binary("delay", access::STATE_SET, "ON", "OFF").with_description("Switch delay time mode"),
            e::numeric("delay_time", access::STATE_SET).with_unit("minute").with_description("Switch delay time").with_value_min(0).with_value_max(10).with_value_step(1),
        ];
        exposes
    },

    extend: [
        tuya::base(),
        tuya::datapoints([
            [2, "state", "onOff"],
            [27, "temperature", "divideBy10"],
            [46, "humidity", "raw"],
            [30, "temperature_calibration", "divideBy2"],
            [29, "temperature_range", "divideBy10"],
            [9, "auto_work", "onOff"],
            [22, "temperature_target", "divideBy10"],
            [8, "mode", #{ lookup: #{ "heating": 0, "dehumidify": 1, "cooling": 2, "wet": 3 } }],
            [56, "delay", "onOff"],
            [55, "delay_time", "raw"],
            [41, "humidity_target", "raw"],
            [42, "humidity_range", "raw"],
            [47, "humidity_calibration", "raw"],
        ]),
    ],
});
