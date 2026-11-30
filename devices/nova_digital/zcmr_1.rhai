// Nova Digital ZCMR-1 — Roller blind motor
// Port of the zigbee-herdsman-converters definition (src/devices/nova_digital.ts, "ZCMR-1").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_dqy15zxy" },
    ],
    model: "ZCMR-1",
    vendor: "Nova Digital",
    description: "Roller blind motor",

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("reverse_direction", access::STATE_SET, ["forward", "back"]).with_description("Reverse the motor direction. This resets the upper and lower limits; recalibrate them using border afterwards."),
        e::enum_("border", access::SET, ["up", "down"]).with_description("Store the current position as the upper or lower limit"),
        e::enum_("situation_set", access::STATE, ["fully_open", "fully_close"]).with_description("Indicates whether 100% represents fully open or fully closed"),
        e::numeric("travel_time", access::STATE).with_unit("ms").with_description("Total calibrated travel time"),
        e::numeric("position_best", access::STATE).with_unit("%").with_description("Preset position stored by the motor").with_value_min(0).with_value_max(100),
    ],

    extend: [
        tuya::base(#{ query_on_configure: true }),
        tuya::datapoints([
            [1, "state", #{ lookup: #{ "OPEN": tuya::enum_(0), "STOP": tuya::enum_(1), "CLOSE": tuya::enum_(2) } }],
            [2, "position", "coverPosition"],
            [3, "position", "coverPosition"],
            [5, "reverse_direction", #{ lookup: #{ "forward": tuya::enum_(0), "back": tuya::enum_(1) } }],
            [10, "travel_time", "raw"],
            [11, "situation_set", #{ lookup: #{ "fully_open": tuya::enum_(0), "fully_close": tuya::enum_(1) } }],
            [16, "border", #{ lookup: #{ "up": tuya::enum_(0), "down": tuya::enum_(1), "up_delete": tuya::enum_(2), "down_delete": tuya::enum_(3), "remove_top_bottom": tuya::enum_(4) } }],
            [19, "position_best", "raw"],
        ]),
    ],
});
