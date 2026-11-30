// Nova Digital SYZB-6W — 6 gang switch 4x4 with backlight and power_behavior
// Port of the zigbee-herdsman-converters definition (src/devices/nova_digital.ts, "SYZB-6W").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_tdhnhhiy" },
    ],
    model: "SYZB-6W",
    vendor: "Nova Digital",
    description: "6 gang switch 4x4 with backlight and power_behavior",
    endpoints: #{ l1: 1, l2: 1, l3: 1, l4: 1, l5: 1, l6: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l2"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l3"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l4"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l5"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l6"),
        e::enum_("power_on_behavior", access::ALL, ["off", "on", "previous"]).with_description("Power on behavior state").with_category("config"),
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
            [14, "power_on_behavior", #{ lookup: #{ "off": tuya::enum_(0), "on": tuya::enum_(1), "previous": tuya::enum_(2) } }],
            [16, "backlight_switch", "onOff"],
        ]),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
