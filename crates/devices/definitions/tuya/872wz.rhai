// Tuya 872WZ — Water level sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "872WZ").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_7yyuo8sr" },
    ],
    model: "872WZ",
    vendor: "Tuya",
    description: "Water level sensor",
    version: "0.0.1",

    exposes: [
        e::enum_("liquid_state", access::STATE, ["low", "normal", "high"]).with_description("Liquid level status"),
        e::numeric("liquid_level_percent", access::STATE).with_unit("%").with_description("Liquid level ratio"),
        e::numeric("liquid_depth", access::STATE).with_unit("m").with_description("Liquid depth"),
        e::numeric("max_set", access::STATE_SET).with_unit("%").with_description("Liquid maximum percentage").with_category("config").with_value_min(0).with_value_max(100).with_value_step(1),
        e::numeric("min_set", access::STATE_SET).with_unit("%").with_description("Liquid minimum percentage").with_category("config").with_value_min(0).with_value_max(100).with_value_step(1),
        e::numeric("liquid_depth_max", access::STATE_SET).with_unit("m").with_description("Distance from sensor to liquid surface").with_category("config").with_value_min(0).with_value_max(5).with_value_step(0.01),
        e::numeric("installation_height", access::STATE_SET).with_unit("m").with_description("Distance from sensor to bottom of the tank").with_category("config").with_value_min(0).with_value_max(5).with_value_step(0.01),
        e::binary("silent_mode", access::STATE_SET, "ON", "OFF").with_description("Mute the buzzer for all alarms").with_category("config"),
        e::numeric("alarm_duration", access::STATE_SET).with_unit("min").with_category("config").with_value_min(1).with_value_max(60).with_value_step(1),
    ],

    extend: [
        force_power_source("Mains (single phase)"),
        tuya::base(#{ force_time_updates: true, query_on_configure: true }),
        tuya::datapoints([
            [1, "liquid_state", "level"],
            [2, "liquid_depth", "divideBy100"],
            [7, "max_set", "raw"],
            [8, "min_set", "raw"],
            [9, "silent_mode", "onOff"],
            [19, "installation_height", "divideBy100"],
            [21, "liquid_depth_max", "divideBy100"],
            [22, "liquid_level_percent", "raw"],
            [27, "alarm_time", "raw"],
            [101, "pump_control", "pumpControl"],
            [102, "hydrate", "raw"],
            [103, "water_drainage", "raw"],
        ]),
    ],
});
