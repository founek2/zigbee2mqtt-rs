// Heiman HS1EB/HS1EB-E — Smart emergency button
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS1EB/HS1EB-E").

device(#{
    fingerprint: [
        #{ model_id: "SOS-EM", manufacturer_name: "HEIMAN" },
        #{ model_id: "SOS-EF-3.0", manufacturer_name: "HEIMAN" },
    ],
    model: "HS1EB/HS1EB-E",
    vendor: "Heiman",
    description: "Smart emergency button",

    exposes: [
        e::battery(),
        e::action(["off", "single", "double", "hold"]),
    ],

    from_zigbee: [fz::command_status_change_notification_action(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
