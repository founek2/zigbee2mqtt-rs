// Zemismart ZN-USC1U-HT — Smart curtain wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/zemismart.ts, "ZN-USC1U-HT").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_mpg22jc1" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_19jwhi8c" },
    ],
    model: "ZN-USC1U-HT",
    vendor: "Zemismart",
    description: "Smart curtain wall switch",

    options: [
        e::binary("invert_cover", access::SET, true, false).with_description("Inverts the reported cover position and the state derived from it, false: open=100,close=0, true: open=0,close=100 (default false)."),
    ],

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
        e::numeric("calibration_time", access::STATE_SET).with_unit("s").with_description("Calibration time in seconds (Please fully close the curtain before set the calibration time)").with_value_min(0).with_value_max(500),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [2, "position", "coverPosition"],
            [8, "motor_direction", "tubularMotorDirection"],
            [10, "calibration_time", "raw"],
        ]),
    ],
});
