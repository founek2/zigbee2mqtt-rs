// Iluminize 5128.10 — Zigbee 3.0 switch shutter SW with level control
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "5128.10").

device(#{
    zigbee_model: ["5128.10"],
    model: "5128.10",
    vendor: "Iluminize",
    description: "Zigbee 3.0 switch shutter SW with level control",
    ota: true,

    exposes: [
        e::cover().with_position(),
    ],

    from_zigbee: [fz::cover_position_via_brightness(), fz::cover_state_via_onoff(), fz::cover_position_tilt()],
    to_zigbee: [tz::cover_state(), tz::cover_via_brightness()],
});
