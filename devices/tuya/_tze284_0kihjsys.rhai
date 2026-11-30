// EyZEE _TZE284_0kihjsys — 5-Gang TZExxx Zigbee Touch Switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "_TZE284_0kihjsys").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_0kihjsys" },
    ],
    model: "_TZE284_0kihjsys",
    vendor: "EyZEE",
    description: "5-Gang TZExxx Zigbee Touch Switch",
    endpoints: #{ l1: 1, l2: 1, l3: 1, l4: 1, l5: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::switch_().with_endpoint("l3"),
        e::switch_().with_endpoint("l4"),
        e::switch_().with_endpoint("l5"),
        e::binary("couple_decouple", access::STATE_SET, "ON", "OFF").with_description("Effective with EyZEE Decouplar switch only. Couple/Decouple: Click ON, then DOUBLE-TAP the physical button to activate Decouple mode. Click OFF, then DOUBLE-TAP the physical button to deactivate Decouple mode."),
        e::enum_("indicator_mode", access::STATE_SET, ["off", "on_off_status", "switch_position"]).with_description("Indicator Mode: off=Backlight off, on_off_status=Red ON / Blue OFF, switch_position=Pink ON / Off when OFF"),
        e::enum_("restart_status_1", access::STATE_SET, ["off", "on", "previous"]).with_description("Power-on behavior for Switch 1"),
        e::enum_("restart_status_2", access::STATE_SET, ["off", "on", "previous"]).with_description("Power-on behavior for Switch 2"),
        e::enum_("restart_status_3", access::STATE_SET, ["off", "on", "previous"]).with_description("Power-on behavior for Switch 3"),
        e::enum_("restart_status_4", access::STATE_SET, ["off", "on", "previous"]).with_description("Power-on behavior for Switch 4"),
        e::enum_("restart_status_5", access::STATE_SET, ["off", "on", "previous"]).with_description("Power-on behavior for Switch 5"),
        e::binary("restart_status", access::STATE_SET, "ON", "OFF").with_description("Global power restoration status"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_l1", "onOff"],
            [2, "state_l2", "onOff"],
            [3, "state_l3", "onOff"],
            [4, "state_l4", "onOff"],
            [5, "state_l5", "onOff"],
            [7, "timer_1", "countdown"],
            [8, "timer_2", "countdown"],
            [9, "timer_3", "countdown"],
            [10, "timer_4", "countdown"],
            [11, "timer_5", "countdown"],
            [14, "restart_status", "onOff"],
            [15, "indicator_mode", #{ lookup: #{ "off": tuya::enum_(0), "on_off_status": tuya::enum_(1), "switch_position": tuya::enum_(2) } }],
            [29, "restart_status_1", "powerOnBehaviorEnum"],
            [30, "restart_status_2", "powerOnBehaviorEnum"],
            [31, "restart_status_3", "powerOnBehaviorEnum"],
            [32, "restart_status_4", "powerOnBehaviorEnum"],
            [33, "restart_status_5", "powerOnBehaviorEnum"],
        ]),
    ],
});
