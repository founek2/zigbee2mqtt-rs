// Nova Digital ZTS-8B — 8 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/nova_digital.ts, "ZTS-8B").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_kow4ok3t" },
    ],
    model: "ZTS-8B",
    vendor: "Nova Digital",
    description: "8 gang switch",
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
        e::enum_("power_on_behavior", access::ALL, ["off", "on", "previous"]).with_label("Power-on behavior").with_description("PowerOnBehavior Status").with_category("config"),
        e::binary("backlight_switch", access::STATE_SET, "ON", "OFF").with_description("Backlight switch"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_l1", "onOff"],
            [2, "state_l2", "onOff"],
            [3, "state_l3", "onOff"],
            [4, "state_l4", "onOff"],
            [5, "state_l5", "onOff"],
            [6, "state_l6", "onOff"],
            [101, "state_l7", "onOff"],
            [102, "state_l8", "onOff"],
            [14, "power_on_behavior", "powerOnBehaviorEnum"],
            [16, "backlight_switch", "onOff"],
        ]),
    ],
});
