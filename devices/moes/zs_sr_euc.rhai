// Moes ZS-SR-EUC — Star ring - smart curtain switch
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "ZS-SR-EUC").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_srmahpwl" },
    ],
    model: "ZS-SR-EUC",
    vendor: "Moes",
    description: "Star ring - smart curtain switch",

    options: [
        e::binary("invert_cover", access::SET, true, false).with_description("Inverts the reported cover position and the state derived from it, false: open=100,close=0, true: open=0,close=100 (default false)."),
    ],

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("calibration", access::STATE_SET, ["START", "END"]).with_description("Calibration"),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [2, "position", #{ from: |v, meta| if v > 100 { if v > 150 { 0 } else { 100 } } else { v }, to: "coverPosition" }],
            [3, "calibration", #{ lookup: #{ "START": tuya::enum_(0), "END": tuya::enum_(1) } }],
            [8, "motor_direction", "tubularMotorDirection"],
        ]),
    ],
});
