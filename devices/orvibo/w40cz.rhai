// ORVIBO W40CZ — Smart curtain motor
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "W40CZ").

device(#{
    zigbee_model: ["093199ff04984948b4c78167c8e7f47e", "c8daea86aa9c415aa524365775b1218c", "c8daea86aa9c415aa524365775b1218"],
    model: "W40CZ",
    vendor: "ORVIBO",
    description: "Smart curtain motor",

    exposes: [
        e::cover().with_position(),
    ],

    from_zigbee: [fz::curtain_position_analog_output(), fz::cover_position_tilt()],
    to_zigbee: [tz::cover_state(), tz::cover_position_tilt()],
});
