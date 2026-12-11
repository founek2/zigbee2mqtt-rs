// Vesternet VES-ZB-REM-013 — Zigbee remote control - 12 button
// Port of the zigbee-herdsman-converters definition (src/devices/vesternet.ts, "VES-ZB-REM-013").

device(#{
    fingerprint: [
        #{ model_id: "ZGRC-KEY-013", sw_build_id: "2.5.3_r20" },
        #{ model_id: "ZGRC-KEY-013", sw_build_id: "2.7.6_r25" },
        #{ model_id: "ZGRC-KEY-013", sw_build_id: "2.7.6_r27" },
    ],
    model: "VES-ZB-REM-013",
    vendor: "Vesternet",
    description: "Zigbee remote control - 12 button",
    publish_duplicate_transaction: true,
    white_label: [
        #{ vendor: "Sunricher", model: "SR-ZG9001K12-DIM-Z4" },
    ],
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::action(["on_1", "off_1", "stop_1", "brightness_move_up_1", "brightness_move_down_1", "brightness_stop_1", "on_2", "off_2", "stop_2", "brightness_move_up_2", "brightness_move_down_2", "brightness_stop_2", "on_3", "off_3", "stop_3", "brightness_move_up_3", "brightness_move_down_3", "brightness_stop_3", "on_4", "off_4", "stop_4", "brightness_move_up_4", "brightness_move_down_4", "brightness_stop_4", "recall_1_1", "recall_1_2", "recall_1_3", "recall_1_4", "recall_2_1", "recall_2_2", "recall_2_3", "recall_2_4"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_move(), fz::command_stop(), fz::command_recall(), #{ cluster: "genPowerCfg", types: ["attributeReport", "readResponse"], convert: |msg, meta| { let payload = #{}; let p = msg.data.batteryPercentageRemaining; if p != () && p < 255 { payload.battery = precision_round(if meta.device.sw_build_id == "2.5.3_r20" { p } else { p / 2.0 }, 2); } payload } }],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("genScenes", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 2 }),
        zcl::bind("genScenes", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 3 }),
        zcl::bind("genScenes", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 4 }),
        zcl::bind("genScenes", #{ endpoint: 4 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
