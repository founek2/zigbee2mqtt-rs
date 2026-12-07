// Moes FWJZCEH18A001 — Roller blind motor 17mm/25mm/28mm
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "FWJZCEH18A001").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_qoi1aqxg" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_u68q868h" },
    ],
    model: "FWJZCEH18A001",
    vendor: "Moes",
    description: "Roller blind motor 17mm/25mm/28mm",

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
        e::enum_("cover_limit", access::STATE_SET, ["set_up", "set_down", "delete_up", "delete_down", "delete_both"]).with_description("Set current position as the limit position").with_category("config"),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [9, "position", "coverPosition"],
            [8, "position", "coverPosition"],
            [11, "motor_direction", "tubularMotorDirection"],
            [13, "battery", #{ from: |v, meta| buffer::from_base64(v).read_uint32_be(0) }],
            [16, "cover_limit", "coverLimit"],
        ]),
    ],
});
