// SONOFF ZBCurtain — Zigbee smart curtain motor
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["ZBCurtain"],
    model: "ZBCurtain",
    vendor: "SONOFF",
    description: "Zigbee smart curtain motor",
    version: "0.0.1",

    exposes: [e::cover_position(), e::battery()],
    from_zigbee: [fz::cover_position_tilt(), fz::battery()],
    to_zigbee: [tz::cover_state(), tz::cover_position_tilt()],

    extend: [
        force_power_source("Battery"),
    ],
});
