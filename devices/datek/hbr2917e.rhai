// Datek HBR2917E — Eva scene selector
// Port of the zigbee-herdsman-converters definition (src/devices/datek.ts, "HBR2917E").

device(#{
    zigbee_model: ["Scene Selector", "SSDS"],
    model: "HBR2917E",
    vendor: "Datek",
    description: "Eva scene selector",

    exposes: [
        e::battery(),
        e::temperature(),
        e::action(["recall_1", "recall_2", "recall_3", "recall_4", "on", "off", "brightness_move_down", "brightness_move_up", "brightness_stop"]),
    ],

    from_zigbee: [fz::temperature(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } }), fz::command_recall(), fz::command_on(), fz::command_off(), fz::command_move(), fz::command_stop()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 600, 3600, 100, #{ endpoint: 1 }),
    ],
});
