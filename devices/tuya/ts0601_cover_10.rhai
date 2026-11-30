// Tuya TS0601_cover_10 — Cover motor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_cover_10").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_clm4gdw4" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_2vfxweng" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_gnw1rril" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_ycke4deo" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_clm4gdw4" },
    ],
    model: "TS0601_cover_10",
    vendor: "Tuya",
    description: "Cover motor",
    white_label: [
        #{ vendor: "Nova Digital", model: "ZC-GM42", description: "Roller blind motor", fingerprint: [#{ manufacturer_name: "_TZE204_ycke4deo" }] },
    ],

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", #{ lookup: #{ "OPEN": tuya::enum_(2), "STOP": tuya::enum_(1), "CLOSE": tuya::enum_(0) } }],
            [2, "position", "coverPosition"],
            [3, "position", "raw"],
            [5, "motor_direction", #{ lookup: #{ "normal": false, "reversed": true } }],
        ]),
    ],
});
