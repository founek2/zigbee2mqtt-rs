// Heimgard Technologies HT-DWM-2 — Door sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heimgard_technologies.ts, "HT-DWM-2").

device(#{
    zigbee_model: ["HT-DWM-2"],
    model: "HT-DWM-2",
    vendor: "Heimgard Technologies",
    description: "Door sensor",
    ota: true,

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
