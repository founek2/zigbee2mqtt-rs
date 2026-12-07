// Tuya TS0726_2_gang_scene_switch — 2 gang switch with scene and backlight
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0726_2_gang_scene_switch").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS0726", manufacturer_name: "_TZ3000_ezqbvrqz" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_ymv5vytn" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_6ahhkwyh" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_zjuvw9zf" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_a4kvf6zd" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ300A_ohjmifiz" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_tlsvxhxc" },
    ],
    model: "TS0726_2_gang_scene_switch",
    vendor: "Tuya",
    description: "2 gang switch with scene and backlight",
    white_label: [
        #{ vendor: "BSEED", model: "EC-GL86ZPCS21", description: "2 gang switch with scene and backlight", fingerprint: [#{ manufacturer_name: "_TZ3002_zjuvw9zf" }] },
        #{ vendor: "BSEED", model: "EC-SL-FK86ZPCS21", description: "2 gang switch with scene and backlight (Neutral line optional)", fingerprint: [#{ manufacturer_name: "_TZ3002_tlsvxhxc" }] },
        #{ vendor: "Mowe", model: "MW782Z", description: "2 gang switch with scene and backlight", fingerprint: [#{ manufacturer_name: "_TZ300A_ohjmifiz" }] },
    ],
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,

    exposes: [
        e::action(["scene_1", "scene_2"]),
    ],

    from_zigbee: [local::fz_ts0726_action()],

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_mode: true, power_on_behavior2: true, backlight_mode_off_on: true, indicator_mode_none_relay_pos: true, on_off_countdown: true, endpoints: ["l1", "l2"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
    ],
});
