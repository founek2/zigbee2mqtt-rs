// Excellux ZG-101K — Scene switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZG-101K").

device(#{
    fingerprint: [
        #{ model_id: "Excellux", manufacturer_name: "DSS0010" },
    ],
    model: "ZG-101K",
    vendor: "Excellux",
    description: "Scene switch",

    exposes: [
        e::battery(),
        e::action(["single", "double", "hold", "brightness_move_to_level", "color_temperature_move", "brightness_step_up", "brightness_step_down", "on", "off"]),
        e::enum_("operation_mode", access::ALL, ["command", "event"]).with_description("Operation mode: \"command\" - for group control, \"event\" - for clicks"),
    ],

    from_zigbee: [fz::command_step(), fz::command_on(), fz::command_off(), fz::command_move_to_color_temp(), fz::command_move_to_level(), tuya::fz_multi_action(), tuya::fz_operation_mode()],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [4, "battery", "raw"],
        ]),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::write("genOnOff", "tuyaOperationMode", "enum8", 1, #{ endpoint: 1 }),
        zcl::read("genOnOff", ["tuyaOperationMode"], #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage", "batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
