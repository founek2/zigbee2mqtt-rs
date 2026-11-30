// Tuya RSH-HS06 — Temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "RSH-HS06").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ysm4dsb1" },
    ],
    model: "RSH-HS06",
    vendor: "Tuya",
    description: "Temperature and humidity sensor",

    exposes: [
        e::temperature(),
        e::humidity(),
        e::enum_("temperature_unit", access::STATE_SET, ["celsius", "fahrenheit"]).with_description("Temperature unit"),
        e::numeric("temperature_calibration", access::STATE_SET).with_unit("°C").with_description("Temperature calibration").with_value_min(-2).with_value_max(2).with_value_step(0.1),
        e::numeric("humidity_calibration", access::STATE_SET).with_unit("%").with_description("Humidity calibration").with_value_min(-30).with_value_max(30).with_value_step(1),
        e::battery(),
    ],

    extend: [
        tuya::base(#{ query_on_device_announce: true, query_on_configure: true }),
        tuya::datapoints([
            [1, "temperature", "divideBy10"],
            [2, "humidity", "raw"],
            [4, "battery", "raw"],
            [9, "temperature_unit", "temperatureUnit"],
            [23, "temperature_calibration", "divideBy10"],
            [24, "humidity_calibration", "raw"],
        ]),
    ],
});
