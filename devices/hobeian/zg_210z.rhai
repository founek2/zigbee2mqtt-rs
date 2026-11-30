// HOBEIAN ZG-210Z — Pressure Sensing Strap/Bed Occupancy Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-210Z").

device(#{
    zigbee_model: ["ZG-210Z"],
    model: "ZG-210Z",
    vendor: "HOBEIAN",
    description: "Pressure Sensing Strap/Bed Occupancy Sensor",

    exposes: [
        e::enum_("pressure_state", access::STATE, ["none", "sit", "sedentary"]).with_description("Pressure state,none: Vacant,sit: Sitting,sedentary: Sedentary"),
        e::numeric("current_pressure", access::STATE).with_unit("x").with_description("Sensing pressure value"),
        e::temperature(),
        e::humidity(),
        e::battery(),
        e::numeric("pressure_intensity", access::ALL).with_unit("x").with_description("Set Sensing pressure intensity value").with_value_min(0).with_value_max(2000).with_value_step(1),
        e::numeric("presence_delay", access::ALL).with_unit("s").with_description("Delay to report no presence").with_value_min(0).with_value_max(3600).with_value_step(1),
        e::numeric("sedentary_reminder", access::ALL).with_unit("minutes").with_description("Set sedentary Reminder Time").with_value_min(0).with_value_max(1440).with_value_step(1),
        e::numeric("temperature_calibration", access::STATE_SET).with_unit("°C").with_description("Temperature calibration").with_value_min(-2).with_value_max(2).with_value_step(0.1),
        e::numeric("humidity_calibration", access::STATE_SET).with_unit("%").with_description("Humidity calibration").with_value_min(-30).with_value_max(30).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "pressure_state", #{ lookup: #{ "none": tuya::enum_(0), "sit": tuya::enum_(1), "sedentary": tuya::enum_(2) } }],
            [2, "current_pressure", "raw"],
            [101, "temperature", "divideBy10"],
            [102, "humidity", "raw"],
            [15, "battery", "raw"],
            [105, "pressure_intensity", "raw"],
            [106, "presence_delay", "raw"],
            [107, "sedentary_reminder", "raw"],
            [103, "temperature_calibration", "divideBy10"],
            [104, "humidity_calibration", "raw"],
        ]),
    ],
});
