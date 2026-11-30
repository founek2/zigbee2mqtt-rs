// Lincukoo CZF02 — Finger Robot
// Port of the zigbee-herdsman-converters definition (src/devices/lincukoo.ts, "CZF02").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_gw05grph" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_chcnj5st" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_pislt0wa" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_gw05grph" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_chcnj5st" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_pislt0wa" },
    ],
    model: "CZF02",
    vendor: "Lincukoo",
    description: "Finger Robot",
    white_label: [
        #{ vendor: "Sygonix", model: "SY-6811314", description: "Zigbee Smart button/switch Pusher", fingerprint: [#{ manufacturer_name: "_TZE284_chcnj5st" }] },
        #{ vendor: "Nous", model: "C2", description: "Button/switch pusher", fingerprint: [#{ manufacturer_name: "_TZE284_pislt0wa" }] },
    ],

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::enum_("switch_states", access::STATE_SET, ["SWITCH"]).with_description("Changes the displayed state to the opposite state").with_category("config"),
        e::enum_("mode", access::STATE_SET, ["button", "switch"]).with_description("Work mode of the finger robot. Button: press and release, Switch: press").with_category("config"),
        e::numeric("button_hold_duration", access::STATE_SET).with_unit("s").with_description("Sets the press duration for button mode").with_category("config").with_value_min(0.3).with_value_max(10).with_value_step(0.1),
        e::enum_("auto_adjustment", access::STATE_SET, ["START"]).with_description("Auto select the end position. Slowly lower the arm until it fully presses the button, and save the result").with_category("config"),
        e::numeric("arm_start_position", access::STATE_SET).with_description("Sets arm position when idle").with_category("config").with_value_min(0).with_value_max(30).with_value_step(1),
        e::numeric("arm_end_position", access::STATE_SET).with_description("Sets arm position when fully pressed").with_category("config").with_value_min(0).with_value_max(30).with_value_step(1),
        e::battery(),
    ],

    extend: [
        tuya::base(#{ query_on_configure: true }),
        tuya::datapoints([
            [1, "state", "onOffFingerbot"],
            [2, "mode", #{ lookup: #{ "button": tuya::enum_(0), "switch": tuya::enum_(1) } }],
            [3, "button_hold_duration", "divideBy10"],
            [5, "arm_end_position", "raw"],
            [6, "arm_start_position", "raw"],
            [8, "battery", "raw"],
            [101, "auto_adjustment", "autoAdjustment"],
            [102, "switch_states", "switchStates"],
        ]),
    ],
});
