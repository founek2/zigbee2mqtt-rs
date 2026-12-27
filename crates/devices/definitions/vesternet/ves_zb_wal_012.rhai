// Vesternet VES-ZB-WAL-012 — Zigbee wall controller - 8 button
// Port of the zigbee-herdsman-converters definition (src/devices/vesternet.ts, "VES-ZB-WAL-012").

device(#{
    fingerprint: [
        #{ model_id: "ZG2833K8_EU05", sw_build_id: "2.5.3_r20" },
        #{ model_id: "ZG2833K8_EU05", sw_build_id: "2.7.6_r25" },
        #{ model_id: "ZG2833K8_EU05", sw_build_id: "2.7.6_r27" },
    ],
    model: "VES-ZB-WAL-012",
    vendor: "Vesternet",
    description: "Zigbee wall controller - 8 button",
    white_label: [
        #{ vendor: "Sunricher", model: "SR-ZG9001K8-DIM" },
    ],
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::action(["on_1", "off_1", "stop_1", "brightness_move_up_1", "brightness_move_down_1", "brightness_stop_1", "on_2", "off_2", "stop_2", "brightness_move_up_2", "brightness_move_down_2", "brightness_stop_2", "on_3", "off_3", "stop_3", "brightness_move_up_3", "brightness_move_down_3", "brightness_stop_3", "on_4", "off_4", "stop_4", "brightness_move_up_4", "brightness_move_down_4", "brightness_stop_4"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_move(), fz::command_stop(), #{ cluster: "genPowerCfg", types: ["attributeReport", "readResponse"], convert: |msg, meta| { let payload = #{}; let p = msg.data.batteryPercentageRemaining; if p != () && p < 255 { payload.battery = precision_round(if meta.device.sw_build_id == "2.5.3_r20" { p } else { p / 2.0 }, 2); } payload } }],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 4 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
    ],
});
