// Tuya TS0601_soil_2 — Soil sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_soil_2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_g2e6cpnw" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_sgabhwa6" },
    ],
    model: "TS0601_soil_2",
    vendor: "Tuya",
    description: "Soil sensor",

    exposes: [
        e::numeric("soil_moisture", access::STATE).with_unit("%").with_description("Measured soil moisture value"),
        e::numeric("temperature", access::STATE).with_unit("°C").with_description("Soil temperature").with_value_min(-10).with_value_max(60),
        e::numeric("temperature_f", access::STATE).with_unit("°F").with_description("Soil temperature").with_value_min(14).with_value_max(140),
        e::numeric("temperature_sensitivity", access::STATE_SET).with_unit("°C").with_description("Temperature sensitivity").with_value_min(0.3).with_value_max(1).with_value_step(0.1),
        e::numeric("humidity_sensitivity", access::STATE_SET).with_unit("%").with_description("Humidity sensitivity").with_value_min(1).with_value_max(5),
        e::enum_("temperature_alarm", access::STATE, ["lower_alarm", "upper_alarm", "cancel"]).with_description("Temperature alarm state"),
        e::enum_("humidity_alarm", access::STATE, ["lower_alarm", "upper_alarm", "cancel"]).with_description("Humidity alarm state"),
        e::numeric("max_temperature_alarm", access::STATE_SET).with_unit("°C").with_description("Upper temperature limit").with_value_min(0).with_value_max(60),
        e::numeric("min_temperature_alarm", access::STATE_SET).with_unit("°C").with_description("Lower temperature limit").with_value_min(0).with_value_max(60),
        e::numeric("max_humidity_alarm", access::STATE_SET).with_unit("%").with_description("Upper humidity limit").with_value_min(0).with_value_max(100),
        e::numeric("min_humidity_alarm", access::STATE_SET).with_unit("%").with_description("Lower humidity limit").with_value_min(0).with_value_max(100),
        e::numeric("schedule_periodic", access::STATE_SET).with_unit("min").with_description("Report sensitivity").with_value_min(5).with_value_max(60),
        e::battery(),
        e::enum_("battery_state", access::STATE, ["low", "medium", "high"]).with_description("State of the battery").with_category("diagnostic"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [3, "soil_moisture", "raw"],
            [5, "temperature", "divideBy10"],
            [14, "battery_state", "batteryState"],
            [15, "battery", "raw"],
            [101, "temperature_alarm", "temperature_humidity_alarm"],
            [102, "humidity_alarm", "temperature_humidity_alarm"],
            [103, "max_temperature_alarm", "divideBy10"],
            [104, "min_temperature_alarm", "divideBy10"],
            [105, "max_humidity_alarm", "raw"],
            [106, "min_humidity_alarm", "raw"],
            [107, "temperature_sensitivity", "divideBy10"],
            [108, "humidity_sensitivity", "raw"],
            [109, "schedule_periodic", "raw"],
            [110, "temperature_f", "divideBy10"],
        ]),
    ],
});
