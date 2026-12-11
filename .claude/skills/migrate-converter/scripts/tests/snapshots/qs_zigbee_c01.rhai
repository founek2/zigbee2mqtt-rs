// Lonsonho QS-Zigbee-C01 — Curtain/blind motor controller
// Port of the zigbee-herdsman-converters definition (src/devices/lonsonho.ts, "QS-Zigbee-C01").

device(#{
    fingerprint: [
        #{ model_id: "TS130F", manufacturer_name: "_TZ3000_vd43bbfq" },
        #{ model_id: "TS130F", manufacturer_name: "_TZ3000_fccpjz5z" },
    ],
    model: "QS-Zigbee-C01",
    vendor: "Lonsonho",
    description: "Curtain/blind motor controller",

    exposes: [
        e::cover().with_position(),
        e::enum_("moving", access::STATE, ["UP", "STOP", "DOWN"]),
        e::binary("calibration", access::ALL, "ON", "OFF"),
        e::binary("motor_reversal", access::ALL, "ON", "OFF"),
        e::numeric("calibration_time", access::ALL).with_unit("s").with_description("Calibration time").with_value_min(0).with_value_max(100),
    ],

    from_zigbee: [fz::cover_position_tilt(#{ cover_inverted: true }), tuya::fz_cover_options()],
    to_zigbee: [tz::cover_state(), tz::cover_position_tilt(#{ cover_inverted: true }), tuya::tz_moes_cover_calibration(), tuya::tz_cover_calibration(), tuya::tz_cover_reversal()],

    extend: [
        custom_cluster("closuresWindowCovering", 258, #{ "tuyaMovingState": #{ id: 61440, type: 48 }, "tuyaCalibration": #{ id: 61441, type: 48 }, "tuyaMotorReversal": #{ id: 61442, type: 48 }, "moesCalibrationTime": #{ id: 61443, type: 33 }, "tuyaSwitchType": #{ id: 32768, type: 48 } }),
        tuya::cover_switch_type(),
    ],
});
