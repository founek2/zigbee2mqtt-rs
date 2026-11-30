// Heiman HS1CA-M — Smart carbon monoxide alarm
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS1CA-M").

device(#{
    zigbee_model: ["CO_V15", "CO_YDLV10", "CO_V16", "1ccaa94c49a84abaa9e38687913947ba", "CO_CTPG"],
    fingerprint: [
        #{ model_id: "TS0212", manufacturer_name: "_TYZB01_wpmo3ja3" },
    ],
    model: "HS1CA-M",
    vendor: "Heiman",
    description: "Smart carbon monoxide alarm",

    exposes: [
        e::carbon_monoxide(),
        e::battery_low(),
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
