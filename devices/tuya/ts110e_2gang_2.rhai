// Tuya TS110E_2gang_2 — 2 channel dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS110E_2gang_2").

device(#{
    fingerprint: [
        #{ model_id: "TS110E", manufacturer_name: "_TZ3210_pagajpog" },
        #{ model_id: "TS110E", manufacturer_name: "_TZ3210_4ubylghk" },
        #{ model_id: "TS110E", manufacturer_name: "_TZ3210_vfwhhldz" },
        #{ model_id: "TS110E", manufacturer_name: "_TZ3210_3mpwqzuu" },
        #{ model_id: "TS110E", manufacturer_name: "_TZ3210_mt5xjoy6" },
    ],
    model: "TS110E_2gang_2",
    vendor: "Tuya",
    description: "2 channel dimmer",
    white_label: [
        #{ vendor: "Nedis", model: "ZBWD20RD", description: "SmartLife Triac Dimmer", fingerprint: [#{ manufacturer_name: "_TZ3210_mt5xjoy6" }] },
    ],
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,

    exposes: [
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::light().with_brightness().with_min_brightness().with_max_brightness().with_endpoint("l1"),
        e::light().with_brightness().with_min_brightness().with_max_brightness().with_endpoint("l2"),
        e::enum_("switch_type", access::ALL, ["toggle", "state", "momentary"]).with_description("Type of the switch").with_category("config").with_endpoint("l1"),
        e::enum_("switch_type", access::ALL, ["toggle", "state", "momentary"]).with_description("Type of the switch").with_category("config").with_endpoint("l2"),
    ],

    from_zigbee: [tuya::fz_ts110e(), tuya::fz_ts110e_switch_type(), tuya::fz_power_on_behavior_1(), fz::on_off()],
    to_zigbee: [tuya::tz_ts110e_onoff_brightness(), tuya::tz_ts110e_options(), tuya::tz_power_on_behavior_1(), tz::light_brightness_move()],

    extend: [
        tuya::base(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
