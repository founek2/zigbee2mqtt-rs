// Moes ZC-LS02 — Roller blind motor
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "ZC-LS02").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_koxaopnk" },
    ],
    model: "ZC-LS02",
    vendor: "Moes",
    description: "Roller blind motor",

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
        e::battery(),
    ],

    extend: [
        tuya::base(#{ query_on_configure: true, query_on_device_announce: true, query_interval_seconds: 86400 }),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [2, "position", "coverPositionInverted"],
            [3, "position", "coverPositionInverted"],
            [5, "motor_direction", #{ lookup: #{ "normal": false, "reversed": true } }],
            [13, "battery", "raw"],
        ]),
    ],
});
