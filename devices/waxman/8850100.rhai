// Waxman 8850100 — leakSMART automatic water shut-off valve 2.0
// Port of the zigbee-herdsman-converters definition (src/devices/waxman.ts, "8850100").

device(#{
    zigbee_model: ["House Water Valve - MDL-TBD", "leakSMART Water Valve v2.10"],
    model: "8850100",
    vendor: "Waxman",
    description: "leakSMART automatic water shut-off valve 2.0",

    exposes: [
        e::battery(),
        e::switch_(),
    ],

    from_zigbee: [fz::battery(), fz::on_off()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("haApplianceEventsAlerts", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
