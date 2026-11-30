// Tuya TS0601_cover_4 — Cover
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_cover_4").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_zah67ekd" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_icka1clh" },
    ],
    model: "TS0601_cover_4",
    vendor: "Tuya",
    description: "Cover",
    white_label: [
        #{ vendor: "Moes", model: "AM43-0.45/40-ES-EB", description: "Roller blind/shades drive motor", fingerprint: [#{ manufacturer_name: "_TZE200_zah67ekd" }, #{ manufacturer_name: "_TZE200_icka1clh" }] },
    ],

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
        e::numeric("motor_speed", access::STATE_SET).with_unit("rpm").with_description("Motor speed").with_value_min(0).with_value_max(255),
        e::enum_("opening_mode", access::STATE_SET, ["tilt", "lift"]).with_description("Opening mode"),
        e::enum_("set_upper_limit", access::SET, ["SET"]).with_description("Set the upper limit, to reset limits use factory_reset"),
        e::enum_("set_bottom_limit", access::SET, ["SET"]).with_description("Set the bottom limit, to reset limits use factory_reset"),
        e::binary("factory_reset", access::SET, true, false).with_description("Factory reset the device"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [2, "position", "coverPosition"],
            [3, "position", "raw"],
            [5, "motor_direction", "tubularMotorDirection"],
            [7, (), ()],
            [101, "opening_mode", #{ lookup: #{ "tilt": tuya::enum_(0), "lift": tuya::enum_(1) } }],
            [102, "factory_reset", "raw"],
            [103, "set_upper_limit", "setLimit"],
            [104, "set_bottom_limit", "setLimit"],
            [105, "motor_speed", "raw"],
        ]),
    ],

    configure: [
        zcl::set_power_source("Mains (single phase)"),
    ],
});
