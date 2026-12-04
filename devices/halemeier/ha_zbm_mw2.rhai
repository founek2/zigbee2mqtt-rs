// Halemeier HA-ZBM-MW2 — S-Mitter basic MultiWhite² 1-channel sender Zigbee 
// Port of the zigbee-herdsman-converters definition (src/devices/halemeier.ts, "HA-ZBM-MW2").

device(#{
    zigbee_model: ["HA-ZBM-MW2"],
    model: "HA-ZBM-MW2",
    vendor: "Halemeier",
    description: "S-Mitter basic MultiWhite² 1-channel sender Zigbee ",

    exposes: [
        e::battery().with_access(access::STATE_GET),
        e::action(["on", "off", "recall_1", "recall_2", "recall_3", "recall_4", "color_temperature_step_up", "color_temperature_step_down", "brightness_step_up", "brightness_step_down"]),
    ],

    from_zigbee: [fz::command_recall(), fz::command_off(), fz::command_on(), fz::command_step_color_temperature(), fz::command_step(), fz::battery()],
    to_zigbee: [tz::battery_percentage_remaining()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
