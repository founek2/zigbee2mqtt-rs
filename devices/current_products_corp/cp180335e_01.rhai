// Current Products Corp CP180335E-01 — Gen. 2 hybrid E-Wand
// Port of the zigbee-herdsman-converters definition (src/devices/current_products_corp.ts, "CP180335E-01").

device(#{
    zigbee_model: ["E-Wand"],
    model: "CP180335E-01",
    vendor: "Current Products Corp",
    description: "Gen. 2 hybrid E-Wand",

    exposes: [
        e::battery(),
        e::cover().with_tilt(),
    ],

    from_zigbee: [fz::cover_position_tilt(#{ state_from_tilt: true }), fz::battery()],
    to_zigbee: [tz::cover_state(), tz::cover_position_tilt(#{ state_from_tilt: true })],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("closuresWindowCovering", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("closuresWindowCovering", "currentPositionTiltPercentage", 1, 65000, 1, #{ endpoint: 1 }),
    ],
});
