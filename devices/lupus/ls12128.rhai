// Lupus LS12128 — Roller shutter
// Port of the zigbee-herdsman-converters definition (src/devices/lupus.ts, "LS12128").

device(#{
    zigbee_model: ["SCM-3-OTA_00.00.03.16TC", "SCM-6-OTA_00.00.03.17TC", "SCM-6-OTA_00.00.03.18TC", "SCM-6-OTA_00.00.03.20TC"],
    model: "LS12128",
    vendor: "Lupus",
    description: "Roller shutter",
    ota: true,

    exposes: [
        e::cover().with_position().set_access("state", access::ALL),
    ],

    from_zigbee: [fz::cover_position_via_brightness(), fz::cover_state_via_onoff()],
    to_zigbee: [tz::cover_via_brightness()],
});
