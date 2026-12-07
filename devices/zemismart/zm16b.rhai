// Zemismart ZM16B — Tubular motor
// Port of the zigbee-herdsman-converters definition (src/devices/zemismart.ts, "ZM16B").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_3mzb0sdz" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_3mzb0sdz" },
    ],
    model: "ZM16B",
    vendor: "Zemismart",
    description: "Tubular motor",

    options: [
        e::binary("invert_cover", access::SET, true, false).with_description("Inverts the reported cover position and the state derived from it, false: open=100,close=0, true: open=0,close=100 (default false)."),
    ],

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
        e::enum_("cover_limit", access::STATE_SET, ["set_up", "set_down", "delete_up", "delete_down", "delete_both"]).with_description("Set current position as the limit position").with_category("config"),
        e::battery().with_access(access::STATE_GET),
    ],
    to_zigbee: [#{ key: ["battery"], convert_get: |key, meta| [zcl::command("manuSpecificTuya", "dataQuery", #{})] }],

    extend: [
        tuya::base(#{ query_on_configure: true, query_on_device_announce: true, query_interval_seconds: 43200 }),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [9, "position", "coverPosition"],
            [8, "position", "coverPosition"],
            [11, "motor_direction", "tubularMotorDirection"],
            [13, "battery", "raw"],
            [16, "cover_limit", "coverLimit"],
        ]),
    ],
});
