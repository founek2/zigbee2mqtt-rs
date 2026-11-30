// AutomatOn CH8Z — Underfloor heating controller - 8 zones
// Port of the zigbee-herdsman-converters definition (src/devices/automaton.ts, "CH8Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_1oft6qso" },
    ],
    model: "CH8Z",
    vendor: "AutomatOn",
    description: "Underfloor heating controller - 8 zones",
    endpoints: #{ l1: 1, l2: 1, l3: 1, l4: 1, l5: 1, l6: 1, l7: 1, l8: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l2"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l3"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l4"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l5"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l6"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l7"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l8"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l1"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l2"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l3"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l4"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l5"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l6"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l7"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l8"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::child_lock(),
    ],

    extend: [
        tuya::base(#{ query_on_configure: true, query_on_device_announce: true }),
        tuya::datapoints([
            [1, "state_l1", "onOff"],
            [2, "state_l2", "onOff"],
            [3, "state_l3", "onOff"],
            [4, "state_l4", "onOff"],
            [5, "state_l5", "onOff"],
            [6, "state_l6", "onOff"],
            [7, "state_l7", "onOff"],
            [8, "state_l8", "onOff"],
            [9, "countdown_l1", "countdown"],
            [10, "countdown_l2", "countdown"],
            [11, "countdown_l3", "countdown"],
            [12, "countdown_l4", "countdown"],
            [13, "countdown_l5", "countdown"],
            [14, "countdown_l6", "countdown"],
            [15, "countdown_l7", "countdown"],
            [16, "countdown_l8", "countdown"],
            [27, "power_on_behavior", "powerOnBehaviorEnum"],
            [29, "child_lock", "lockUnlock"],
        ]),
    ],
});
