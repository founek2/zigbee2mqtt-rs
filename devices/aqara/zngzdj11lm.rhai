// Aqara ZNGZDJ11LM — Roller shade controller
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "ZNGZDJ11LM").

device(#{
    zigbee_model: ["lumi.curtain.aq2"],
    model: "ZNGZDJ11LM",
    vendor: "Aqara",
    description: "Roller shade controller",
    white_label: [
        #{ vendor: "Aqara", model: "SRSC-M01" },
    ],
    ota: true,

    exposes: [
        e::cover().with_position().set_access("state", access::ALL),
        e::binary("running", access::STATE, true, false).with_description("Whether the motor is moving or not"),
    ],

    from_zigbee: [lumi::fz_basic(), lumi::fz_curtain_position(), lumi::fz_curtain_position_tilt()],
    to_zigbee: [lumi::tz_curtain_position_state(), lumi::tz_curtain_options()],

    extend: [
        lumi::zigbee_ota(),
    ],
});
