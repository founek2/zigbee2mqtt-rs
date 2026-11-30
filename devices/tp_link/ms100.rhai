// TP-Link MS100 — Smart motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tplink.ts, "MS100").

device(#{
    zigbee_model: ["MS100"],
    model: "MS100",
    vendor: "TP-Link",
    description: "Smart motion sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1(), fz::battery()],

    extend: [
        illuminance(),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::set_power_source("Battery"),
    ],
});
