// Sinopé VA4200WZ — Zigbee smart water valve (3/4")
// Port of the zigbee-herdsman-converters definition (src/devices/sinope.ts, "VA4200WZ").

device(#{
    zigbee_model: ["VA4200WZ"],
    model: "VA4200WZ",
    vendor: "Sinopé",
    description: "Zigbee smart water valve (3/4\")",

    exposes: [
        e::binary("state", access::ALL, "OPEN", "CLOSE").with_description("Valve state if open or closed"),
        e::numeric("position", access::ALL).with_description("Position of the valve").with_value_min(0).with_value_max(100),
        e::battery_low(),
        e::battery(),
    ],

    from_zigbee: [fz::cover_position_via_brightness(), fz::cover_state_via_onoff(), fz::battery()],
    to_zigbee: [tz::cover_via_brightness()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("genLevelCtrl", "currentLevel", 1, 3600, 1, #{ endpoint: 1 }),
    ],
});
