// Novato ZSM-01 — Curtain motor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZSM-01").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_zofmmt9s" },
    ],
    model: "ZSM-01",
    vendor: "Novato",
    description: "Curtain motor",

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
        e::enum_("click_control", access::STATE_SET, ["up", "down"]).with_description("Step control"),
        e::numeric("favorite_position", access::STATE_SET).with_unit("%").with_description("Store the preferred cover position").with_category("config").with_value_min(0).with_value_max(100).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [9, "position", "coverPosition"],
            [8, "position", "coverPosition"],
            [11, "motor_direction", "tubularMotorDirection"],
            [19, "favorite_position", "raw"],
            [20, "click_control", "clickControl"],
        ]),
    ],
});
