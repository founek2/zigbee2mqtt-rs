// ORVIBO W45CZ — Smart curtain motor
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "W45CZ").

device(#{
    zigbee_model: ["428f8caf93574815be1a98fa6732c3ea"],
    model: "W45CZ",
    vendor: "ORVIBO",
    description: "Smart curtain motor",

    exposes: [
        e::cover().with_position(),
    ],

    from_zigbee: [fz::curtain_position_analog_output(), fz::cover_position_tilt()],
    to_zigbee: [tz::cover_state(), tz::cover_position_tilt()],
});
