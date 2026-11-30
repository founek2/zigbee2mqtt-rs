// Heiman HS3SA/HS1SA — Smart smoke alarm
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS3SA/HS1SA").

device(#{
    zigbee_model: ["SmokeSensor-N", "SmokeSensor-EM"],
    model: "HS3SA/HS1SA",
    vendor: "Heiman",
    description: "Smart smoke alarm",

    exposes: [
        e::smoke(),
        e::battery_low(),
        e::battery(),
        e::binary("test", access::STATE, true, false).with_description("Indicates whether the device is being tested"),
    ],

    from_zigbee: [fz::ias_smoke_alarm_1(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
