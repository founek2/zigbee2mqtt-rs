// Tuya TS0726_switch_4g_2s — COSWALL smart switch (4 gang + 2 scene)
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0726_switch_4g_2s").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_sal078g8" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_sfh0jtz0" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3000_cumqn2av" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ300A_fhbcipep" },
    ],
    model: "TS0726_switch_4g_2s",
    vendor: "Tuya",
    description: "COSWALL smart switch (4 gang + 2 scene)",
    endpoints: #{ l1: 1, l2: 2, l3: 3, l4: 4, l5: 5, l6: 6 },
    multi_endpoint: true,

    exposes: [
        e::action(["scene_1", "scene_2", "scene_3", "scene_4", "scene_5", "scene_6"]),
    ],

    from_zigbee: [local::fz_ts0726_action()],

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_mode: true, power_on_behavior2: true, backlight_mode_off_on: true, endpoints: ["l1", "l2", "l3", "l4"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
        zcl::bind("genOnOff", #{ endpoint: 5 }),
        zcl::bind("genOnOff", #{ endpoint: 6 }),
    ],
});
