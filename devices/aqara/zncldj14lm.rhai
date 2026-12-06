// Aqara ZNCLDJ14LM — Curtain controller C2
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "ZNCLDJ14LM").

device(#{
    zigbee_model: ["lumi.curtain.hagl07"],
    model: "ZNCLDJ14LM",
    vendor: "Aqara",
    description: "Curtain controller C2",
    ota: true,

    exposes: [
        e::cover().with_position().set_access("state", access::ALL),
        e::binary("reverse_direction", access::ALL, true, false).with_description("Whether the curtain direction is inverted"),
        e::binary("hand_open", access::ALL, true, false).with_description("Pulling curtains by hand starts the motor"),
        e::binary("running", access::STATE, true, false).with_description("Whether the motor is moving or not"),
        e::enum_("motor_state", access::STATE, ["closing", "opening", "stopped"]).with_description("The current state of the motor."),
        e::power_outage_count(false).with_description("Number of power outages (since last pairing)"),
    ],

    from_zigbee: [lumi::fz_basic(), lumi::fz_curtain_position(), lumi::fz_curtain_status(), lumi::fz_curtain_options()],
    to_zigbee: [lumi::tz_curtain_position_state(), lumi::tz_curtain_hand_open(), lumi::tz_curtain_reverse(), lumi::tz_curtain_limits_calibration_zncldj14lm()],

    extend: [
        lumi::zigbee_ota(),
    ],
});
