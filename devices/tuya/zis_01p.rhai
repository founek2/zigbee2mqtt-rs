// Novato ZIS-01P — Dual-tech presence sensor (PIR + radar)
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZIS-01P").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_vceqncho" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_who1jxwd" },
    ],
    model: "ZIS-01P",
    vendor: "Novato",
    description: "Dual-tech presence sensor (PIR + radar)",

    exposes: [
        e::occupancy(),
        e::illuminance(),
        e::battery(),
        e::numeric("presence_distance", access::STATE_SET).with_description("Maximum detection distance (1=~2m, 2=~4m, 3=~6m)").with_value_min(1).with_value_max(3).with_value_step(1),
        e::numeric("presence_sensitivity", access::STATE_SET).with_description("Radar presence detection sensitivity (1=Low, 2=Medium, 3=High)").with_value_min(1).with_value_max(3).with_value_step(1),
        e::binary("radar_switch", access::STATE_SET, "ON", "OFF").with_description("Enable or disable radar detection"),
        e::numeric("pir_sensitivity", access::STATE_SET).with_description("PIR motion sensor sensitivity (1=Low, 2=Medium, 3=High)").with_value_min(1).with_value_max(3).with_value_step(1),
        e::numeric("delay_time", access::STATE_SET).with_unit("s").with_description("Time delay before reporting no presence (factory default: 30 s)").with_value_min(10).with_value_max(9600).with_value_step(1),
        e::binary("led_switch", access::STATE_SET, "ON", "OFF").with_description("Enable or disable LED indicator"),
        e::numeric("radar_threshold", access::STATE_SET).with_description("Radar detection threshold, advanced calibration (factory default: 15; manufacturer-recommended range: 10-15)").with_category("config").with_value_min(5).with_value_max(255).with_value_step(1),
        e::numeric("pir_threshold", access::STATE_SET).with_description("PIR detection threshold, advanced calibration (factory default: 20)").with_category("config").with_value_min(1).with_value_max(250).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "occupancy", "trueFalse1"],
            [101, "radar_delay", "raw"],
            [102, "presence_distance", "raw"],
            [103, "presence_sensitivity", "raw"],
            [104, "radar_switch", "onOff"],
            [105, "pir_sensitivity", "raw"],
            [106, "delay_time", "raw"],
            [107, "led_switch", "onOff"],
            [108, "illuminance", "raw"],
            [109, "battery", "raw"],
            [160, "pir_threshold", "raw"],
            [161, "pir_trigger_pulses", "raw"],
            [162, "pir_trigger_time", "raw"],
            [163, "pir_lock_time", "raw"],
            [164, "radar_threshold", "raw"],
            [165, "radar_distance_door_test", "raw"],
        ]),
    ],
});
