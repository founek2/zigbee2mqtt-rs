// Tuya TS0726_4_gang_scene_switch — 4 gang switch with scene and backlight
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0726_4_gang_scene_switch").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS0726", manufacturer_name: "_TZ3000_rsylfthg" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_umdkr64x" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_hkaktryd" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_pzao9ls1" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ300A_vkflnsl0" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_eda6eitk" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3000_hurauima" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_tdf2m4ch" },
    ],
    model: "TS0726_4_gang_scene_switch",
    vendor: "Tuya",
    description: "4 gang switch with scene and backlight",
    white_label: [
        #{ vendor: "BSEED", model: "EC-GL86ZPCS41", description: "4 gang switch with scene and backlight", fingerprint: [#{ manufacturer_name: "_TZ3002_pzao9ls1" }] },
        #{ vendor: "BSEED", model: "EC-SL-FK86ZPCS41", description: "4 gang switch with scene and backlight (Neutral line optional)", fingerprint: [#{ manufacturer_name: "_TZ3002_eda6eitk" }] },
        #{ vendor: "Mowe", model: "MW784Z", description: "4 gang switch with scene and backlight", fingerprint: [#{ manufacturer_name: "_TZ300A_vkflnsl0" }] },
    ],
    endpoints: #{ l1: 1, l2: 2, l3: 3, l4: 4 },
    multi_endpoint: true,

    exposes: [
        e::action(["scene_1", "scene_2", "scene_3", "scene_4"]),
    ],

    from_zigbee: [local::fz_ts0726_action()],

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_mode: true, power_on_behavior2: true, backlight_mode_off_on: #{ unless_manufacturer: ["_TZ3002_tdf2m4ch"] }, indicator_mode_none_relay_pos: true, on_off_countdown: #{ unless_manufacturer: ["_TZ3002_tdf2m4ch"] }, endpoints: ["l1", "l2", "l3", "l4"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
    ],
});
