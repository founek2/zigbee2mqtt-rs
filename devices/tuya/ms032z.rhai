// Tuya MS032Z — LED smart stair light controller (32 steps)
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "MS032Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_rovbuqdo" },
    ],
    model: "MS032Z",
    vendor: "Tuya",
    description: "LED smart stair light controller (32 steps)",

    exposes: [
        e::light().with_brightness().set_access("state", access::STATE_SET).set_access("brightness", access::STATE_SET),
        e::enum_("effect", access::STATE_SET, ["running_water", "septum", "full_bright", "following", "colorful", "smear"]).with_description("Running-light effect. Applies to the steps and the side strip together"),
        e::numeric("speed", access::STATE_SET).with_description("Speed at which the steps light up one after another").with_value_min(1).with_value_max(100).with_value_step(1),
        e::numeric("step_count", access::STATE_SET).with_description("Number of steps connected").with_value_min(1).with_value_max(32).with_value_step(1),
        e::numeric("light_off_delay", access::STATE_SET).with_unit("s").with_description("Time the lights stay on after the motion sensor stops detecting").with_value_min(1).with_value_max(30).with_value_step(1),
        e::binary("motion_up", access::STATE, "ON", "OFF").with_description("Motion detected by the sensor at the top of the stairs"),
        e::binary("motion_down", access::STATE, "ON", "OFF").with_description("Motion detected by the sensor at the bottom of the stairs"),
        e::numeric("strip_led_count", access::STATE_SET).with_description("Number of LEDs on the addressable strip").with_value_min(1).with_value_max(1024).with_value_step(1),
        e::enum_("rgb_order", access::STATE_SET, ["RGB", "RBG", "GRB", "GBR", "BRG", "BGR"]).with_description("Colour channel order of the addressable strip"),
        e::enum_("led_chip", access::STATE_SET, ["WS2811", "DMX512", "FW1935", "type_3", "type_4", "type_5", "type_6", "type_7", "type_8", "type_9", "type_10", "type_11", "type_12", "type_13", "type_14", "type_15"]).with_description("LED driver chip used by the strip"),
    ],

    extend: [
        tuya::base(#{ query_on_configure: true, query_on_device_announce: true }),
        tuya::datapoints([
            [1, "state", "onOff"],
            [102, "strip_led_count", "raw"],
            [103, "rgb_order", #{ lookup: #{ "RGB": tuya::enum_(0), "RBG": tuya::enum_(1), "GRB": tuya::enum_(2), "GBR": tuya::enum_(3), "BRG": tuya::enum_(4), "BGR": tuya::enum_(5) }, fallback: "unknown" }],
            [112, "led_chip", #{ lookup: #{ "WS2811": tuya::enum_(0), "DMX512": tuya::enum_(1), "FW1935": tuya::enum_(2), "type_3": tuya::enum_(3), "type_4": tuya::enum_(4), "type_5": tuya::enum_(5), "type_6": tuya::enum_(6), "type_7": tuya::enum_(7), "type_8": tuya::enum_(8), "type_9": tuya::enum_(9), "type_10": tuya::enum_(10), "type_11": tuya::enum_(11), "type_12": tuya::enum_(12), "type_13": tuya::enum_(13), "type_14": tuya::enum_(14), "type_15": tuya::enum_(15) }, fallback: "unknown" }],
            [124, "step_count", "raw"],
            [125, "effect", #{ lookup: #{ "running_water": 1, "septum": 2, "full_bright": 3, "following": 4, "colorful": 5, "smear": 6 }, fallback: "unknown" }],
            [126, "speed", "raw"],
            [127, "brightness", #{ scale: [0, 254, 0, 100] }],
            [128, "motion_up", "onOff"],
            [129, "motion_down", "onOff"],
            [134, "light_off_delay", "raw"],
        ]),
    ],
});
