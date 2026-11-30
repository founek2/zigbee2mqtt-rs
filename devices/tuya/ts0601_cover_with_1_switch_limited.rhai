// Tuya TS0601_cover_with_1_switch_limited — Cover switch (without position control) with 1-gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_cover_with_1_switch_limited").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_pxbjch8m" },
    ],
    model: "TS0601_cover_with_1_switch_limited",
    vendor: "Tuya",
    description: "Cover switch (without position control) with 1-gang switch",

    options: [
        e::binary("invert_cover", access::SET, true, false).with_description("Inverts the reported cover position and the state derived from it, false: open=100,close=0, true: open=0,close=100 (default false)."),
    ],

    exposes: [
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::cover(),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [7, "state_l1", "onOff"],
            [8, "motor_direction", "tubularMotorDirection"],
        ]),
        device_endpoints(#{ endpoints: [["l1", 1]] }),
    ],
});
