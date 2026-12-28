// Lonsonho VM-Zigbee-S02-0-10V — 2 channel Zigbee 0-10V dimmer module
// Port of the zigbee-herdsman-converters definition (src/devices/lonsonho.ts, "VM-Zigbee-S02-0-10V").

device(#{
    fingerprint: [
        #{ model_id: "TS0603", manufacturer_name: "_TZE600_wxq8dpha\u0000" },
    ],
    model: "VM-Zigbee-S02-0-10V",
    vendor: "Lonsonho",
    description: "2 channel Zigbee 0-10V dimmer module",
    endpoints: #{ l1: 1, l2: 1, l3: 1 },
    multi_endpoint: true,

    exposes: [
        tuya::exposes::light_brightness_with_min_max().with_endpoint("l1"),
        tuya::exposes::light_brightness_with_min_max().with_endpoint("l2"),
        tuya::exposes::countdown().with_endpoint("l1"),
        tuya::exposes::countdown().with_endpoint("l2"),
        tuya::exposes::switch_type().with_endpoint("l1"),
        tuya::exposes::switch_type().with_endpoint("l2"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_l1", "onOff"],
            [2, "brightness_l1", "scale0_254to0_1000"],
            [3, "min_brightness_l1", "scale0_254to0_1000"],
            [4, "switch_type_l1", "switchType"],
            [5, "max_brightness_l1", "scale0_254to0_1000"],
            [6, "countdown_l1", "raw"],
            [7, "state_l2", "onOff"],
            [8, "brightness_l2", "scale0_254to0_1000"],
            [9, "min_brightness_l2", "scale0_254to0_1000"],
            [10, "switch_type_l2", "switchType"],
            [11, "max_brightness_l2", "scale0_254to0_1000"],
            [12, "countdown_l2", "raw"],
            [14, "power_on_behavior", "powerOnBehaviorEnum"],
        ]),
    ],
});
