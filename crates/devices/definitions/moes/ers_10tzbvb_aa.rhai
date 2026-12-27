// Moes ERS-10TZBVB-AA — Smart button
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "ERS-10TZBVB-AA").

device(#{
    zigbee_model: ["ZG-101ZL"],
    fingerprint: [
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_ja5osu5g" },
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_kjfzuycl" },
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_egvb1p2g" },
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_kaflzta4" },
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_lrfvzq1e" },
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_wc3gjyp3" },
    ],
    model: "ERS-10TZBVB-AA",
    vendor: "Moes",
    description: "Smart button",
    white_label: [
        #{ vendor: "Loginovo", model: "ZG-101ZL", description: "Smart button", fingerprint: [#{ manufacturer_name: "_TZ3000_ja5osu5g" }, #{ manufacturer_name: "_TZ3000_lrfvzq1e" }, #{ manufacturer_name: "_TZ3000_kaflzta4" }, #{ manufacturer_name: "_TZ3000_wc3gjyp3" }] },
    ],

    exposes: [
        e::action(["single", "double", "hold", "brightness_move_to_level", "color_temperature_move", "brightness_step_up", "brightness_step_down", "on", "off"]),
        e::battery(),
        e::enum_("operation_mode", access::ALL, ["command", "event"]).with_description("Operation mode: \"command\" - for group control, \"event\" - for clicks"),
    ],

    from_zigbee: [fz::command_step(), fz::command_on(), fz::command_off(), fz::command_move_to_color_temp(), fz::command_move_to_level(), tuya::fz_multi_action(), tuya::fz_operation_mode(), fz::battery()],
    to_zigbee: [tuya::tz_operation_mode()],

    extend: [
        custom_cluster("genOnOff", 6, #{ "tuyaBacklightSwitch": #{ id: 20480, type: 48, write: true, max: 255 }, "tuyaBacklightMode": #{ id: 32769, type: 48, write: true, max: 255 }, "moesStartUpOnOff": #{ id: 32770, type: 48, write: true, max: 255 }, "tuyaOperationMode": #{ id: 32772, type: 48, write: true, max: 255 } }, #{ commands: #{ "tuyaCountdown": #{ id: 240, parameters: [#{ "name": "data", "type": 1008 }] }, "tuyaAction2": #{ id: 252, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "tuyaAction": #{ id: 253, parameters: [#{ "name": "value", "type": 32, "max": 255 }, #{ "name": "data", "type": 1008 }] } } }),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::optional(zcl::write("genOnOff", "tuyaOperationMode", "enum8", 1, #{ endpoint: 1 })),
        zcl::read("genOnOff", ["tuyaOperationMode"], #{ endpoint: 1 }),
        zcl::optional(zcl::read("57345", [0xd011], #{ endpoint: 1 })),
        zcl::read("genPowerCfg", ["batteryVoltage", "batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
