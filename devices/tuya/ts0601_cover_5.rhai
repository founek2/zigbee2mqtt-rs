// Tuya TS0601_cover_5 — Curtain/blind switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_cover_5").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_p6vz3wzt" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_p6vz3wzt" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_b7kbnl6q" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_uqfph8ah" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_waa352qv" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_pxwixtky" },
    ],
    model: "TS0601_cover_5",
    vendor: "Tuya",
    description: "Curtain/blind switch",
    white_label: [
        #{ vendor: "Homeetec", model: "37022483", description: "Curtain/blind switch", fingerprint: [#{ manufacturer_name: "_TZE200_p6vz3wzt" }] },
        #{ vendor: "BSEED", model: "_TZE284_uqfph8ah", description: "Curtain/blind switch", fingerprint: [#{ manufacturer_name: "_TZE284_uqfph8ah" }] },
        #{ vendor: "Moes", model: "ZRS-USC-WH", description: "Smart curtain switch", fingerprint: [#{ manufacturer_name: "_TZE284_b7kbnl6q" }] },
    ],

    options: [
        e::binary("invert_cover", access::SET, true, false).with_description("Inverts the reported cover position and the state derived from it, false: open=100,close=0, true: open=0,close=100 (default false)."),
    ],

    exposes: |device, options| {
        let exposes = [
            e::cover().with_position().set_access("position", access::STATE_SET),
            e::enum_("calibration", access::STATE_SET, ["START", "END"]).with_description("Calibration"),
            e::binary("backlight_mode", access::STATE_SET, "ON", "OFF").with_description("Backlight"),
            e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
        ];
        if device.manufacturer_name == "_TZE284_uqfph8ah" {
            exposes += [
                e::numeric("quick_calibration", access::STATE_SET).with_unit("s").with_description("Set quick calibration").with_value_min(1).with_value_max(120),
                e::enum_("indicator_mode", access::STATE_SET, ["relay", "pos", "none"]).with_description("LED indicator mode"),
            ];
        } else {
            exposes += [
                e::binary("child_lock", access::STATE_SET, "ON", "OFF").with_description("Child Lock"),
            ];
        }
        exposes
    },

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", #{ lookup: #{ "OPEN": tuya::enum_(0), "STOP": tuya::enum_(1), "CLOSE": tuya::enum_(2) }, when: [#{ device: #{ manufacturer_name: ["_TZE284_waa352qv"] }, lookup: #{ "STOP": tuya::enum_(0), "CLOSE": tuya::enum_(1), "OPEN": tuya::enum_(2) } }] }],
            [2, "position", "coverPosition"],
            [3, "calibration", #{ lookup: #{ "START": tuya::enum_(0), "END": tuya::enum_(1) } }],
            [7, "backlight_mode", "onOff"],
            [8, "motor_direction", "tubularMotorDirection"],
            [10, "quick_calibration", "raw"],
            [14, "indicator_mode", #{ lookup: #{ "relay": tuya::enum_(0), "pos": tuya::enum_(1), "none": tuya::enum_(2) } }],
            [103, "child_lock", "onOff"],
        ]),
    ],
});
