// Climax SCM-5ZBS — Roller shutter
// Port of the zigbee-herdsman-converters definition (src/devices/climax.ts, "SCM-5ZBS").

device(#{
    zigbee_model: ["SCM-3_00.00.03.15"],
    model: "SCM-5ZBS",
    vendor: "Climax",
    description: "Roller shutter",

    exposes: [
        e::cover().with_position().set_access("state", access::ALL),
    ],

    from_zigbee: [fz::cover_position_via_brightness(), fz::cover_state_via_onoff()],
    to_zigbee: [tz::cover_via_brightness()],
});
