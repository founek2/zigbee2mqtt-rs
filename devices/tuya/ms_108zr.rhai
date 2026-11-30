// Moes MS-108ZR — Zigbee + RF curtain switch module
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "MS-108ZR").

device(#{
    fingerprint: [
        #{ model_id: "TS130F", manufacturer_name: "_TZ3000_1dd0d5yi" },
    ],
    model: "MS-108ZR",
    vendor: "Moes",
    description: "Zigbee + RF curtain switch module",
    ota: true,

    exposes: [
        e::cover().with_position(),
        e::numeric("calibration_time", access::ALL).with_unit("s").with_value_min(0).with_value_max(500),
        e::enum_("moving", access::STATE, ["UP", "STOP", "DOWN"]),
        e::binary("motor_reversal", access::ALL, "ON", "OFF"),
    ],

    from_zigbee: [tuya::fz_cover_options(), fz::cover_position_tilt(#{ cover_inverted: true })],
    to_zigbee: [tz::cover_state(), tuya::tz_moes_cover_calibration(), tz::cover_position_tilt(#{ cover_inverted: true }), tuya::tz_cover_reversal()],

    extend: [
        tuya::base(),
        tuya::cover_cluster(),
        tuya::cover_switch_type(),
    ],
});
