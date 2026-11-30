// Tuya TS0301_cover_2 — Cover motor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0301_cover_2").

device(#{
    fingerprint: [
        #{ model_id: "TS0301", manufacturer_name: "_TZE210_xgzzuerd" },
    ],
    model: "TS0301_cover_2",
    vendor: "Tuya",
    description: "Cover motor",

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("motor_state", access::STATE, ["opening", "closing", "stopped"]).with_description("Current motor movement status").with_category("diagnostic"),
        e::enum_("click_control", access::STATE_SET, ["up", "down"]).with_description("Step control"),
        e::binary("slow_mode", access::STATE_SET, "ON", "OFF").with_description("Operate the motor slower and quieter than normal").with_category("config"),
        e::numeric("favorite_position", access::STATE_SET).with_unit("%").with_description("Store the preferred cover position").with_category("config").with_value_min(0).with_value_max(100).with_value_step(1),
        e::enum_("cover_limit", access::STATE_SET, ["set_up", "set_down", "delete_up", "delete_down", "delete_both"]).with_description("Set current position as the limit position").with_category("config"),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
        e::enum_("cover_type", access::STATE_SET, ["roman_pole", "roller_blind", "canopy_curtain", "roman_blind", "honeycomb_curtain"]).with_description("Type of window covers installed").with_category("config"),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [3, "motor_state", "motorState"],
            [7, "slow_mode", "onOffEnumOn1"],
            [9, "position", "coverPosition"],
            [8, "position", "coverPosition"],
            [11, "motor_direction", "tubularMotorDirection"],
            [13, "battery", "raw"],
            [15, "cover_type", "coverType"],
            [16, "cover_limit", "coverLimit"],
            [19, "favorite_position", "raw"],
            [20, "click_control", "clickControl"],
        ]),
    ],
});
