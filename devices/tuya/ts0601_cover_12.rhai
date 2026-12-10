// Tuya TS0601_cover_12 — Curtain motor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_cover_12").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_mlglxwp3" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_tgl8i2np" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_a0hirjnh" },
    ],
    model: "TS0601_cover_12",
    vendor: "Tuya",
    description: "Curtain motor",
    white_label: [
        #{ vendor: "Tuya", model: "TS0601_cover_13", description: "Curtain motor", fingerprint: [#{ manufacturer_name: "_TZE204_tgl8i2np" }] },
        #{ vendor: "Tuya", model: "TS0601_cover_14", description: "Curtain motor", fingerprint: [#{ manufacturer_name: "_TZE284_a0hirjnh" }] },
    ],

    exposes: |device, options| {
        let exposes = [
            e::cover().with_position().set_access("position", access::STATE_SET),
            e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
            e::enum_("motor_state", access::STATE, ["opening", "closing", "stopped"]).with_description("Current motor movement status").with_category("diagnostic"),
            e::numeric("total_time", access::STATE).with_unit("ms").with_description("Total running time in milliseconds"),
            e::enum_("situation_set", access::STATE_SET, ["fully_close", "fully_open"]).with_description("Set fully open or fully close position"),
            e::text("fault", access::STATE).with_description("Fault details"),
        ];
        if device.manufacturer_name == "_TZE204_tgl8i2np" {
            exposes += [
                e::binary("auto_power", access::STATE_SET, true, false),
            ];
        } else if device.manufacturer_name == "_TZE284_a0hirjnh" {
            exposes += [
                e::numeric("favorite_position", access::STATE_SET).with_unit("%").with_description("Store the preferred cover position").with_category("config").with_value_min(0).with_value_max(100).with_value_step(1),
            ];
        } else {
            exposes += [
                e::battery(),
            ];
        }
        exposes
    },

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [2, "position", "coverPosition"],
            [3, "position", "coverPosition"],
            [5, "motor_direction", "tubularMotorDirection"],
            [6, "auto_power", "raw"],
            [7, "motor_state", "motorState"],
            [10, "total_time", "raw"],
            [11, "situation_set", #{ lookup: #{ "fully_close": tuya::enum_(0), "fully_open": tuya::enum_(1) } }],
            [12, "fault", "raw"],
            [19, "favorite_position", "raw"],
            [103, "battery", "raw"],
        ]),
    ],
});
