// Lonsonho TS130F_dual — Dual curtain/blind module
// Port of the zigbee-herdsman-converters definition (src/devices/lonsonho.ts, "TS130F_dual").

device(#{
    fingerprint: [
        #{ model_id: "TS130F", manufacturer_name: "_TZ3000_j1xl73iw" },
        #{ model_id: "TS130F", manufacturer_name: "_TZ3000_kmsbwdol" },
        #{ model_id: "TS130F", manufacturer_name: "_TZ3000_esynmmox" },
        #{ model_id: "TS130F", manufacturer_name: "_TZ3000_l6iqph4f" },
        #{ model_id: "TS130F", manufacturer_name: "_TZ3000_xdo0hj1k" },
        #{ model_id: "TS130F", manufacturer_name: "_TZ3000_bmhwnl7s" },
        #{ model_id: "TS130F", manufacturer_name: "_TZ3000_wvedmwyp" },
    ],
    model: "TS130F_dual",
    vendor: "Lonsonho",
    description: "Dual curtain/blind module",
    white_label: [
        #{ vendor: "Girier", model: "TS130F_GIRIER_DUAL", description: "Dual smart curtain switch", fingerprint: [#{ manufacturer_name: "_TZ3000_j1xl73iw" }] },
    ],
    endpoints: #{ left: 1, right: 2 },
    multi_endpoint: true,

    exposes: [
        e::enum_("moving", access::STATE, ["UP", "STOP", "DOWN"]).with_endpoint("left"),
        e::enum_("moving", access::STATE, ["UP", "STOP", "DOWN"]).with_endpoint("right"),
        e::numeric("calibration_time", access::ALL).with_unit("s").with_description("Calibration time").with_value_min(0).with_value_max(500).with_endpoint("left"),
        e::numeric("calibration_time", access::ALL).with_unit("s").with_description("Calibration time").with_value_min(0).with_value_max(500).with_endpoint("right"),
        e::cover().with_position().with_endpoint("left"),
        e::binary("calibration", access::ALL, "ON", "OFF").with_endpoint("left"),
        e::binary("motor_reversal", access::ALL, "ON", "OFF").with_endpoint("left"),
        e::cover().with_position().with_endpoint("right"),
        e::binary("calibration", access::ALL, "ON", "OFF").with_endpoint("right"),
        e::binary("motor_reversal", access::ALL, "ON", "OFF").with_endpoint("right"),
    ],

    from_zigbee: [fz::cover_position_tilt(#{ cover_inverted: true }), tuya::fz_cover_options()],
    to_zigbee: [tz::cover_state(), tz::cover_position_tilt(#{ cover_inverted: true }), tuya::tz_cover_calibration(), tuya::tz_cover_reversal()],

    extend: [
        tuya::cover_cluster(),
        tuya::cover_switch_type(),
    ],
});
