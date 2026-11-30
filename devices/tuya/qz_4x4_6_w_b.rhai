// Nova Digital QZ-4x4-6 W/B — Quartzo 6 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "QZ-4x4-6 W/B").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_hyssaqjk" },
    ],
    model: "QZ-4x4-6 W/B",
    vendor: "Nova Digital",
    description: "Quartzo 6 gang switch",
    endpoints: #{ l1: 1, l2: 1, l3: 1, l4: 1, l5: 1, l6: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l2"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l3"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l4"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l5"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l6"),
        e::binary("backlight_switch", access::STATE_SET, "ON", "OFF").with_description("Turns the backlight on or off"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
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
            [14, "power_on_behavior", "powerOnBehaviorEnum"],
            [16, "backlight_switch", "onOff"],
        ]),
    ],
});
