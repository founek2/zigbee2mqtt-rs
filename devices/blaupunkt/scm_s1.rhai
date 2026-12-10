// Blaupunkt SCM-S1 — Roller shutter
// Port of the zigbee-herdsman-converters definition (src/devices/blaupunkt.ts, "SCM-S1").

device(#{
    zigbee_model: ["SCM-2_00.00.03.15", "SCM-R_00.00.03.15TC", "SCM_00.00.03.14TC", "SCM_00.00.03.05TC"],
    model: "SCM-S1",
    vendor: "Blaupunkt",
    description: "Roller shutter",

    exposes: [
        e::cover().with_position().set_access("state", access::ALL),
    ],

    from_zigbee: [fz::cover_position_via_brightness(), fz::cover_state_via_onoff()],
    to_zigbee: [tz::cover_via_brightness()],

    configure: [
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::optional(zcl::report("genLevelCtrl", "currentLevel", 1, 3600, 1, #{ endpoint: 1 })),
    ],
});
