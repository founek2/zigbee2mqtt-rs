// Heiman HS2RNL — Smart repeater & night light
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS2RNL").

device(#{
    zigbee_model: ["RouteLight-EF-3.0"],
    model: "HS2RNL",
    vendor: "Heiman",
    description: "Smart repeater & night light",

    exposes: [
        e::switch_(),
        e::battery(),
    ],

    from_zigbee: [fz::on_off(), fz::battery()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
