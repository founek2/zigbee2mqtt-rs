// TP-Link CS100 — Contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tplink.ts, "CS100").

device(#{
    zigbee_model: ["CS100"],
    model: "CS100",
    vendor: "TP-Link",
    description: "Contact sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::set_power_source("Battery"),
    ],
});
