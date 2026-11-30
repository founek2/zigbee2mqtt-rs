// Vimar 03982 — Roller shutter with slat orientation and change-over relay
// Port of the zigbee-herdsman-converters definition (src/devices/vimar.ts, "03982").

device(#{
    zigbee_model: ["Window_Cov_Module_v1.0"],
    model: "03982",
    vendor: "Vimar",
    description: "Roller shutter with slat orientation and change-over relay",

    exposes: [
        e::cover().with_position(),
    ],

    from_zigbee: [fz::cover_position_tilt()],
    to_zigbee: [tz::cover_state(), tz::cover_position_tilt()],
});
