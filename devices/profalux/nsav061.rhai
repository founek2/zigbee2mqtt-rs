// Profalux NSAV061 — Cover
// Port of the zigbee-herdsman-converters definition (src/devices/profalux.ts, "NSAV061").

device(#{
    fingerprint: [
        #{ manufacturer_id: 4368, endpoints: [#{ id: 1, profile_id: 260, device_id: 512, input_clusters: [0, 3, 4, 5, 6, 8, 10, 21, 256, 64544, 64545], output_clusters: [3, 64544] }] },
    ],
    model: "NSAV061",
    vendor: "Profalux",
    description: "Cover",

    exposes: [
        e::cover().with_position().set_access("state", access::ALL),
    ],

    from_zigbee: [fz::cover_position_via_brightness(), fz::cover_state_via_onoff()],
    to_zigbee: [tz::cover_via_brightness()],

    configure: [
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::report("genLevelCtrl", "currentLevel", 1, 3600, 1, #{ endpoint: 1 }),
    ],
});
