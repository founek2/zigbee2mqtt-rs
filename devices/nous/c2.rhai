// Nous C2 — Button/switch pusher
// Port of the zigbee-herdsman-converters definition "CZF02" (Lincukoo, src/devices/lincukoo.ts); C2 is its
// whitelabel identified by the manufacturer name `tuya.whitelabel("Nous", "C2", ..., ["_TZE284_pislt0wa"])`.

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_pislt0wa" },
    ],
    model: "C2",
    vendor: "Nous",
    description: "Button/switch pusher",
    extend: [
        tuya::base(#{ query_on_configure: true }),
        tuya::datapoints([
        [1, "state", "onOffFingerbot"],
        [2, "mode", #{ lookup: #{ button: tuya::enum_(0), "switch": tuya::enum_(1) } }],
        [3, "button_hold_duration", "divideBy10"],  // springback_time
        [5, "arm_end_position", "raw"],  // initial_percent
        [6, "arm_start_position", "raw"],  // end_percent
        [8, "battery", "raw"],
        [101, "auto_adjustment", "autoAdjustment"],  // auto
        [102, "switch_states", "switchStates"],  // switching_display_status
        ]),
    ],
    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::enum_("switch_states", access::STATE_SET, ["SWITCH"]).with_description("Changes the displayed state to the opposite state").with_category("config"),
        e::enum_("mode", access::STATE_SET, ["button", "switch"]).with_description("Work mode of the finger robot. Button: press and release, Switch: press").with_category("config"),
        e::numeric("button_hold_duration", access::STATE_SET).with_unit("s").with_value_min(0.3).with_value_max(10).with_value_step(0.1).with_description("Sets the press duration for button mode").with_category("config"),
        e::enum_("auto_adjustment", access::STATE_SET, ["START"]).with_description("Auto select the end position. Slowly lower the arm until it fully presses the button, and save the result").with_category("config"),
        e::numeric("arm_start_position", access::STATE_SET).with_value_min(0).with_value_max(30).with_value_step(1).with_description("Sets arm position when idle").with_category("config"),
        e::numeric("arm_end_position", access::STATE_SET).with_value_min(0).with_value_max(30).with_value_step(1).with_description("Sets arm position when fully pressed").with_category("config"),
        e::numeric("battery", access::STATE).with_unit("%").with_value_min(0).with_value_max(100).with_description("Remaining battery in %, can take up to 24 hours before reported").with_category("diagnostic"),
    ],
});
