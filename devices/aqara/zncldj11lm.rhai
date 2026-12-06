// Aqara ZNCLDJ11LM — Curtain controller
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "ZNCLDJ11LM").

device(#{
    zigbee_model: ["lumi.curtain"],
    model: "ZNCLDJ11LM",
    vendor: "Aqara",
    description: "Curtain controller",
    ota: true,

    exposes: [
        e::cover().with_position().set_access("state", access::ALL),
        e::binary("running", access::STATE, true, false).with_description("Whether the motor is moving or not"),
        e::enum_("motor_state", access::STATE, ["stopped", "opening", "closing"]).with_description("Motor state"),
    ],

    from_zigbee: [lumi::fz_basic(), lumi::fz_curtain_position(), lumi::fz_curtain_position_tilt()],
    to_zigbee: [lumi::tz_curtain_position_state(), lumi::tz_curtain_options()],

    extend: [
        lumi::zigbee_ota(),
        lumi::read_position_on_report("genBasic"),
    ],
});
