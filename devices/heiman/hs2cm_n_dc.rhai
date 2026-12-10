// Heiman HS2CM-N-DC — Gear window shade motor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS2CM-N-DC").

device(#{
    zigbee_model: ["CurtainMo-EF-3.0", "CurtainMo-EF"],
    model: "HS2CM-N-DC",
    vendor: "Heiman",
    description: "Gear window shade motor",

    exposes: [
        e::cover().with_position().set_access("state", access::ALL),
    ],

    from_zigbee: [fz::cover_position_via_brightness()],
    to_zigbee: [tz::cover_via_brightness()],

    configure: [
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genLevelCtrl", "currentLevel", 1, 3600, 1, #{ endpoint: 1 }),
    ],
});
