// Tuya OXT-4CH-RELAY-AC — 4 channel relay module
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "OXT-4CH-RELAY-AC").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_f5efvtbv" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_m9dzckna" },
    ],
    model: "OXT-4CH-RELAY-AC",
    vendor: "Tuya",
    description: "4 channel relay module",
    white_label: [
        #{ vendor: "Tuya", model: "OXT-4CH-RELAY-DC", description: "4 channel relay module DC", fingerprint: [#{ manufacturer_name: "_TZE204_m9dzckna" }] },
    ],
    endpoints: #{ l1: 1, l2: 1, l3: 1, l4: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l2"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l3"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l4"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l1"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l2"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l3"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l4"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config").with_endpoint("l1"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config").with_endpoint("l2"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config").with_endpoint("l3"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config").with_endpoint("l4"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_l1", "onOff"],
            [2, "state_l2", "onOff"],
            [3, "state_l3", "onOff"],
            [4, "state_l4", "onOff"],
            [7, "countdown_l1", "countdown"],
            [8, "countdown_l2", "countdown"],
            [9, "countdown_l3", "countdown"],
            [10, "countdown_l4", "countdown"],
            [14, "power_on_behavior_l1", "powerOnBehavior"],
            [15, "power_on_behavior_l2", "powerOnBehavior"],
            [16, "power_on_behavior_l3", "powerOnBehavior"],
            [17, "power_on_behavior_l4", "powerOnBehavior"],
        ]),
    ],
});
