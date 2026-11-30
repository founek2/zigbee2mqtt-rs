// Heiman HS1SA-E — Smart smoke alarm
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS1SA-E").

device(#{
    zigbee_model: ["SMOK_V16", "SMOK_V15", "b5db59bfd81e4f1f95dc57fdbba17931", "98293058552c49f38ad0748541ee96ba", "SMOK_YDLV10", "FB56-SMF02HM1.4", "SmokeSensor-N-3.0", "319fa36e7384414a9ea62cba8f6e7626", "c3442b4ac59b4ba1a83119d938f283ab", "SmokeSensor-EF-3.0", "SMOK_HV14", "SMOK_YDLV10N"],
    model: "HS1SA-E",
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
