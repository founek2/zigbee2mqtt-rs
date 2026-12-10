// Lupus 12031 — Roller shutter
// Port of the zigbee-herdsman-converters definition (src/devices/lupus.ts, "12031").

device(#{
    zigbee_model: ["SCM_00.00.03.11TC"],
    model: "12031",
    vendor: "Lupus",
    description: "Roller shutter",

    exposes: [
        e::cover().with_position().set_access("state", access::ALL),
    ],

    from_zigbee: [fz::cover_position_via_brightness(), fz::cover_state_via_onoff()],
    to_zigbee: [tz::cover_via_brightness()],
});
