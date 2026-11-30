// Feibit SBM01ZB — Human body movement sensor
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "SBM01ZB").

device(#{
    zigbee_model: ["FNB56-BOT06FB2.3", "FNB56-BOT06FB2.8", "FB56-BOT02HM1.2"],
    model: "SBM01ZB",
    vendor: "Feibit",
    description: "Human body movement sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryAlarmState", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryAlarmState"], #{ endpoint: 1 }),
    ],
});
