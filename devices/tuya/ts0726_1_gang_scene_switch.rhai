// Tuya TS0726_1_gang_scene_switch — 1 gang switch with scene and backlight
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0726_1_gang_scene_switch").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS0726", manufacturer_name: "_TZ3000_5kxl9esg" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_jn2x20tg" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ300A_rncj86af" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_xkxgfxsg" },
    ],
    model: "TS0726_1_gang_scene_switch",
    vendor: "Tuya",
    description: "1 gang switch with scene and backlight",
    white_label: [
        #{ vendor: "BSEED", model: "EC-GL86ZPCS11", description: "1 gang switch with scene and backlight", fingerprint: [#{ manufacturer_name: "_TZ3002_jn2x20tg" }] },
        #{ vendor: "BSEED", model: "EC-SL-FK86ZPCS11", description: "1 gang switch with scene and backlight (Neutral line optional)", fingerprint: [#{ manufacturer_name: "_TZ3002_xkxgfxsg" }] },
        #{ vendor: "Mowe", model: "MW781Z", description: "1 gang switch with scene and backlight", fingerprint: [#{ manufacturer_name: "_TZ300A_rncj86af" }] },
    ],

    exposes: [
        e::action(["scene_1"]),
    ],

    from_zigbee: [local::fz_ts0726_action()],

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_mode: true, power_on_behavior2: true, backlight_mode_off_on: true, indicator_mode_none_relay_pos: true, on_off_countdown: true, inching_switch: #{ if_manufacturer: ["_TZ300A_rncj86af"] } }),
        custom_cluster("manuSpecificTuya4", 57344, #{ "random_timing": #{ id: 53249, type: 66 }, "cycle_timing": #{ id: 53250, type: 66 }, "inching": #{ id: 53251, type: 66 } }, #{ commands: #{ "setRandomTiming": #{ id: 247, parameters: [#{ "name": "payload", "type": 1008 }] }, "setCycleTiming": #{ id: 248, parameters: [#{ "name": "payload", "type": 1008 }] }, "setInchingSwitch": #{ id: 251, parameters: [#{ "name": "payload", "type": 1008 }] } } }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
