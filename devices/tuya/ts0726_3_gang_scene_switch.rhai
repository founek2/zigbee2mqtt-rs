// Tuya TS0726_3_gang_scene_switch — 3 gang switch with scene and backlight
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0726_3_gang_scene_switch").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS0726", manufacturer_name: "_TZ3000_noru9tix" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_rbnycsav" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_kq3kqwjt" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_ybtqbyk3" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_iedhxgyi" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_vsom92pp" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ300A_vqrs45nj" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3000_cziew6eu" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3000_r2fgo9ks" },
    ],
    model: "TS0726_3_gang_scene_switch",
    vendor: "Tuya",
    description: "3 gang switch with scene and backlight",
    white_label: [
        #{ vendor: "BSEED", model: "EC-GL86ZPCS31", description: "3 gang switch with scene and backlight", fingerprint: [#{ manufacturer_name: "_TZ3002_iedhxgyi" }] },
        #{ vendor: "BSEED", model: "EC-SL-FK86ZPCS31", description: "3 gang switch with scene and backlight (Neutral line optional)", fingerprint: [#{ manufacturer_name: "_TZ3002_vsom92pp" }, #{ manufacturer_name: "_TZ3000_r2fgo9ks" }] },
        #{ vendor: "Zemismart", model: "KES-606US-L3-EESS", description: "3 gang switch with neutral", fingerprint: [#{ manufacturer_name: "_TZ3000_cziew6eu" }] },
        #{ vendor: "Mowe", model: "MW783Z", description: "3 gang switch with scene and backlight", fingerprint: [#{ manufacturer_name: "_TZ300A_vqrs45nj" }] },
    ],
    endpoints: #{ l1: 1, l2: 2, l3: 3 },
    multi_endpoint: true,

    exposes: [
        e::action(["scene_1", "scene_2", "scene_3"]),
    ],

    from_zigbee: [local::fz_ts0726_action()],

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_mode: true, power_on_behavior2: true, backlight_mode_off_on: true, indicator_mode_none_relay_pos: true, on_off_countdown: true, inching_switch: #{ if_manufacturer: ["_TZ300A_vqrs45nj"] }, endpoints: ["l1", "l2", "l3"] }),
        custom_cluster("manuSpecificTuya4", 57344, #{ "random_timing": #{ id: 53249, type: 66 }, "cycle_timing": #{ id: 53250, type: 66 }, "inching": #{ id: 53251, type: 66 } }, #{ commands: #{ "setRandomTiming": #{ id: 247, parameters: [#{ "name": "payload", "type": 1008 }] }, "setCycleTiming": #{ id: 248, parameters: [#{ "name": "payload", "type": 1008 }] }, "setInchingSwitch": #{ id: 251, parameters: [#{ "name": "payload", "type": 1008 }] } } }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
    ],
});
