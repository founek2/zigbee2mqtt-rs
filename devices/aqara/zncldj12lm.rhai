// Aqara ZNCLDJ12LM — Curtain controller B1
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "ZNCLDJ12LM").

device(#{
    zigbee_model: ["lumi.curtain.hagl04"],
    model: "ZNCLDJ12LM",
    vendor: "Aqara",
    description: "Curtain controller B1",
    ota: true,

    exposes: [
        e::cover().with_position().set_access("state", access::ALL),
        e::battery(),
        e::binary("running", access::STATE, true, false).with_description("Whether the motor is moving or not"),
        e::enum_("motor_state", access::STATE, ["closing", "opening", "stopped"]).with_description("The current state of the motor."),
        e::power_outage_count(false).with_description("Number of power outages (since last pairing)"),
    ],

    from_zigbee: [lumi::fz_basic(), lumi::fz_curtain_position(), lumi::fz_curtain_position_tilt(), lumi::fz_curtain_status()],
    to_zigbee: [lumi::tz_curtain_position_state(), lumi::tz_curtain_options()],

    extend: [
        lumi::zigbee_ota(),
        lumi::read_position_on_report("genAnalogOutput"),
    ],
});
