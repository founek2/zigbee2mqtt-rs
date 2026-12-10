// HOBEIAN ZG-222Z — Water leak detector
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-222Z").

device(#{
    zigbee_model: ["ZG-222Z"],
    model: "ZG-222Z",
    vendor: "HOBEIAN",
    description: "Water leak detector",

    exposes: [
        e::water_leak(),
        e::battery_low(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
