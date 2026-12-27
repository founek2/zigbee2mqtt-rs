// Vesternet VES-ZB-WAL-006 — Zigbee wall controller - 2 button
// Port of the zigbee-herdsman-converters definition (src/devices/vesternet.ts, "VES-ZB-WAL-006").

device(#{
    fingerprint: [
        #{ model_id: "ZG2833K2_EU07", sw_build_id: "2.5.3_r20" },
        #{ model_id: "ZG2833K2_EU07", sw_build_id: "2.7.6_r25" },
    ],
    model: "VES-ZB-WAL-006",
    vendor: "Vesternet",
    description: "Zigbee wall controller - 2 button",
    white_label: [
        #{ vendor: "Sunricher", model: "SR-ZG9001K2-DIM2" },
    ],
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::action(["on_1", "off_1", "stop_1", "brightness_move_up_1", "brightness_move_down_1", "brightness_stop_1"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_move(), fz::command_stop(), #{ cluster: "genPowerCfg", types: ["attributeReport", "readResponse"], convert: |msg, meta| { let payload = #{}; let p = msg.data.batteryPercentageRemaining; if p != () && p < 255 { payload.battery = precision_round(if meta.device.sw_build_id == "2.5.3_r20" { p } else { p / 2.0 }, 2); } payload } }],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
    ],
});
