// Tuya ZF24Pro — Tuya Temperature & Humidity Human Presence Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZF24Pro").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_vosmoqsg" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_ewn672ef" },
    ],
    model: "ZF24Pro",
    vendor: "Tuya",
    description: "Tuya Temperature & Humidity Human Presence Sensor",
    white_label: [
        #{ vendor: "Tuya", model: "ZT24Pro", description: "Tuya Temperature & Humidity Human Presence Sensor", fingerprint: [#{ manufacturer_name: "_TZE28C1000000_ewn672ef" }] },
    ],

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::numeric("distance", access::STATE).with_unit("m").with_description("Object distance"),
        e::illuminance(),
        e::temperature(),
        e::humidity(),
        e::numeric("move_sensitivity", access::STATE_SET).with_description("Mobility sensitivity").with_value_min(1).with_value_max(10).with_value_step(1),
        e::numeric("presence_sensitivity", access::STATE_SET).with_description("Presence sensitivity").with_value_min(1).with_value_max(10).with_value_step(1),
        e::numeric("presence_timeout", access::STATE_SET).with_unit("s").with_description("Presence state timeout time").with_value_min(1).with_value_max(600).with_value_step(1),
        e::numeric("detection_distance_max", access::STATE_SET).with_unit("m").with_description("Maximum detection distance").with_value_min(0.75).with_value_max(9).with_value_step(0.75),
        e::numeric("temperature_correction", access::STATE_SET).with_unit("℃").with_description("temperature_correction").with_value_min(-1.5).with_value_max(1.5).with_value_step(0.5),
        e::numeric("humidity_correction", access::STATE_SET).with_unit("%").with_description("humidity_correction").with_value_min(-10).with_value_max(10).with_value_step(1),
        e::binary("state", access::STATE_SET, "ON", "OFF").with_description("Function"),
        e::binary("living_room", access::STATE_SET, "ON", "OFF").with_description("Living room"),
        e::binary("bedroom", access::STATE_SET, "ON", "OFF").with_description("Bedroom"),
        e::binary("bathroom", access::STATE_SET, "ON", "OFF").with_description("Bathroom"),
        e::binary("sleep", access::STATE_SET, "ON", "OFF").with_description("Sleep"),
        e::binary("radar_switch", access::STATE_SET, "ON", "OFF").with_description("Radar switch"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse1"],
            [2, "move_sensitivity", "raw"],
            [4, "detection_distance_max", "divideBy100"],
            [9, "distance", "divideBy100"],
            [22, "temperature", "divideBy10"],
            [23, "humidity", "raw"],
            [101, "presence_timeout", "raw"],
            [102, "illuminance", "raw"],
            [103, "presence_sensitivity", "raw"],
            [104, "state", "onOff"],
            [105, "living_room", "onOff"],
            [106, "bedroom", "onOff"],
            [107, "bathroom", "onOff"],
            [108, "sleep", "onOff"],
            [109, "radar_switch", "onOff"],
            [110, "temperature_correction", "divideBy10"],
            [111, "humidity_correction", "raw"],
        ]),
    ],
});
