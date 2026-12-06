// Sercomm AL-PIR02 — PIR motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sercomm.ts, "AL-PIR02").

device(#{
    zigbee_model: ["SZ-PIR02_SF", "SZ-PIR02"],
    model: "AL-PIR02",
    vendor: "Sercomm",
    description: "PIR motion sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1(), fz::battery(#{ voltage_to_percentage: "3V_2100" })],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
