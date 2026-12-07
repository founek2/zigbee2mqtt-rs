// Ronco RM28-LE — Zigbee roller shade motor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "RM28-LE").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_fodv6bkr" },
    ],
    model: "RM28-LE",
    vendor: "Ronco",
    description: "Zigbee roller shade motor",

    options: [
        e::binary("invert_cover", access::SET, true, false).with_description("Inverts the reported cover position and the state derived from it, false: open=100,close=0, true: open=0,close=100 (default false)."),
    ],

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::binary("slow_mode", access::STATE_SET, "ON", "OFF").with_description("Operate the motor slower and quieter than normal").with_category("config"),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
        e::binary("auto_power", access::STATE_SET, true, false).with_description("Auto-complete open/close when curtain is manually pulled"),
        e::enum_("motor_state", access::STATE, ["opening", "closing", "stopped"]).with_description("Current motor movement status").with_category("diagnostic"),
        e::enum_("countdown", access::STATE_SET, ["cancel", "1h", "2h", "3h", "4h"]).with_description("Countdown timer to trigger open/close"),
        e::numeric("countdown_left", access::STATE).with_unit("s").with_description("Remaining countdown time in seconds"),
        e::numeric("time_total", access::STATE).with_unit("ms").with_description("Full travel time in ms, populated after calibration"),
        e::enum_("situation_set", access::STATE, ["fully_open", "fully_close"]).with_description("Whether motor treats 100% as fully open or fully closed"),
        e::binary("motor_fault", access::STATE, true, false).with_description("Motor hardware fault"),
        e::battery(),
        e::enum_("cover_limit", access::STATE_SET, ["set_up", "set_down", "delete_up", "delete_down", "delete_both"]).with_description("Set current position as the limit position").with_category("config"),
        e::numeric("favorite_position", access::STATE_SET).with_unit("%").with_description("Store the preferred cover position").with_category("config").with_value_min(0).with_value_max(100).with_value_step(1),
        e::enum_("click_control", access::STATE_SET, ["up", "down"]).with_description("Step control"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [2, "position", "coverPosition"],
            [3, "position", "coverPosition"],
            [4, "slow_mode", "onOffEnumOn1"],
            [5, "motor_direction", "tubularMotorDirection"],
            [6, "auto_power", "onOff"],
            [7, "motor_state", "motorState"],
            [8, "countdown", #{ lookup: #{ "cancel": tuya::enum_(0), "1h": tuya::enum_(1), "2h": tuya::enum_(2), "3h": tuya::enum_(3), "4h": tuya::enum_(4) } }],
            [9, "countdown_left", "raw"],
            [10, "time_total", "raw"],
            [11, "situation_set", #{ lookup: #{ "fully_open": tuya::enum_(0), "fully_close": tuya::enum_(1) } }],
            [12, "motor_fault", #{ from: |v, meta| v != 0 }],
            [13, "battery", "raw"],
            [16, "cover_limit", "coverLimit"],
            [19, "favorite_position", "raw"],
            [20, "click_control", "clickControl"],
        ]),
    ],
});
