// Qmotion HDM40PV620 — Motorized roller blind
// Port of the zigbee-herdsman-converters definition (src/devices/qmotion.ts, "HDM40PV620").

device(#{
    zigbee_model: ["Honeycomb Internal Battery", "Rollershade Internal Battery"],
    model: "HDM40PV620",
    vendor: "Qmotion",
    description: "Motorized roller blind",

    exposes: [
        e::cover().with_position(),
        e::battery(),
    ],

    from_zigbee: [fz::identify(), fz::cover_position_tilt(), fz::battery()],
    to_zigbee: [tz::cover_state(), tz::cover_position_tilt()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("closuresWindowCovering", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("closuresWindowCovering", "currentPositionLiftPercentage", 1, 65000, 1, #{ endpoint: 1 }),
    ],
});
