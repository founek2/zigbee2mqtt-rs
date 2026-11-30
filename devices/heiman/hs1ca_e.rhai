// Heiman HS1CA-E — Smart carbon monoxide alarm
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS1CA-E").

device(#{
    zigbee_model: ["COSensor-EM", "COSensor-N", "COSensor-EF-3.0"],
    model: "HS1CA-E",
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
    ],
});
