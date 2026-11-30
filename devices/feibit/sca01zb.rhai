// Feibit SCA01ZB — Smart carbon monoxide sensor
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "SCA01ZB").

device(#{
    zigbee_model: ["FNB56-COS06FB1.7", "FNB56-COS06FB2.1", "FB56-COS02HM1.4"],
    model: "SCA01ZB",
    vendor: "Feibit",
    description: "Smart carbon monoxide sensor",

    exposes: [
        e::carbon_monoxide(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_carbon_monoxide_alarm_1(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryAlarmState", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryAlarmState"], #{ endpoint: 1 }),
    ],
});
