// Novato ZSN-03P — Temperature & humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZSN-03P").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_rjjsib2d" },
    ],
    model: "ZSN-03P",
    vendor: "Novato",
    description: "Temperature & humidity sensor",

    exposes: [
        e::temperature(),
        e::humidity(),
        e::enum_("battery_state", access::STATE, ["low", "medium", "high"]).with_description("State of the battery").with_category("diagnostic"),
        e::enum_("temperature_unit", access::STATE_SET, ["celsius", "fahrenheit"]).with_description("Temperature unit"),
        e::numeric("temperature_calibration", access::STATE_SET).with_unit("°C").with_description("Temperature calibration offset").with_value_min(-2).with_value_max(2).with_value_step(0.1),
        e::numeric("humidity_calibration", access::STATE_SET).with_unit("%").with_description("Humidity calibration offset").with_value_min(-10).with_value_max(10).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "temperature", "divideBy10"],
            [2, "humidity", "raw"],
            [3, "battery_state", "batteryState"],
            [9, "temperature_unit", "temperatureUnitEnum"],
            [23, "temperature_calibration", "divideBy10"],
            [24, "humidity_calibration", "raw"],
        ]),
    ],
});
