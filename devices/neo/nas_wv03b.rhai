// NEO NAS-WV03B — Smart sprinkler timer with measurements
// Port of the zigbee-herdsman-converters definition (src/devices/neo.ts, "NAS-WV03B").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_rzrrjkz2" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_rzrrjkz2" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_uab532m0" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_uab532m0" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_nnhwcvbk" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_nnhwcvbk" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_z7a2jmyy" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_z7a2jmyy" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_4fblxpma" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_4fblxpma" },
    ],
    model: "NAS-WV03B",
    vendor: "NEO",
    description: "Smart sprinkler timer with measurements",
    white_label: [
        #{ vendor: "Nous", model: "L14", description: "Smart water valve", fingerprint: [#{ manufacturer_name: "_TZE204_nnhwcvbk" }, #{ manufacturer_name: "_TZE284_nnhwcvbk" }] },
        #{ vendor: "NEO", model: "NAS-WV05B2", description: "Smart sprinkler timer", fingerprint: [#{ manufacturer_name: "_TZE284_rzrrjkz2" }, #{ manufacturer_name: "_TZE284_uab532m0" }] },
        #{ vendor: "NEO", model: "NAS-WV05B2-L", description: "Smart sprinkler timer", fingerprint: [#{ manufacturer_name: "_TZE284_z7a2jmyy" }] },
    ],
    ota: true,

    exposes: |device, options| {
        let exposes = [
            e::switch_().set_access("state", access::STATE_SET),
            e::enum_("status", access::STATE, ["off", "on_auto", "button_locked", "on_manual_app", "on_manual_button"]).with_description("Status"),
            e::enum_("refresh", access::STATE_SET, ["refresh"]).with_description("Refresh the device status").with_category("config"),
            e::numeric("countdown", access::STATE_SET).with_unit("min").with_description("Turn off the sprinkler after set duration (one time action)").with_value_min(1).with_value_max(240).with_value_step(1),
        ];
        if device.manufacturer_name in ["_TZE204_z7a2jmyy", "_TZE284_z7a2jmyy"] {
            exposes += [
                e::numeric("on_with_countdown", access::STATE_SET).with_unit("min").with_description("Turn on the sprinkler and start countdown").with_value_min(1).with_value_max(240).with_value_step(1),
                e::numeric("countdown_left", access::STATE).with_unit("min").with_description("Time left in the countdown").with_value_min(0).with_value_max(240).with_value_step(1),
                e::numeric("single_watering_duration", access::STATE).with_unit("s").with_description("Duration of last watering"),
                e::binary("flow_switch", access::STATE_SET, "ON", "OFF").with_description("Enables water flow measurement, and automatically turn off the sprinkler when flow is 0 for ~30s"),
                e::numeric("quantitative_watering", access::STATE_SET).with_unit("L").with_description("Turn on the sprinkler with a set amount of water").with_value_min(1).with_value_max(10000).with_value_step(1),
                e::numeric("single_watering_amount", access::STATE).with_unit("L").with_description("Quantity of last watering"),
                e::numeric("surplus_flow", access::STATE).with_unit("L").with_description("Remaining amount"),
                e::numeric("water_current", access::STATE).with_unit("L/min").with_description("Current water flow").with_value_min(0).with_value_step(0.001),
                e::numeric("water_total", access::STATE).with_unit("L").with_description("Total watering amount").with_value_min(0).with_value_step(0.001),
            ];
        } else if device.manufacturer_name in ["_TZE204_4fblxpma", "_TZE284_4fblxpma"] {
            exposes += [
                e::numeric("countdown_left", access::STATE).with_unit("min").with_description("Time left in the countdown").with_value_min(0).with_value_max(240).with_value_step(1),
                e::numeric("single_watering_duration", access::STATE).with_unit("s").with_description("Duration of last watering"),
                e::binary("flow_switch", access::STATE_SET, "ON", "OFF").with_description("Enables water flow measurement, and automatically turn off the sprinkler when flow is 0 for ~30s"),
                e::numeric("quantitative_watering", access::STATE_SET).with_unit("gal").with_description("Turn on the sprinkler with a set amount of water").with_value_min(1).with_value_max(10000).with_value_step(1),
                e::numeric("single_watering_amount", access::STATE).with_unit("gal").with_description("Quantity of last watering"),
                e::numeric("surplus_flow", access::STATE).with_unit("gal").with_description("Remaining amount"),
                e::numeric("water_current", access::STATE).with_unit("gal/min").with_description("Current water flow").with_value_min(0).with_value_step(0.001),
                e::numeric("water_total", access::STATE).with_unit("gal").with_description("Total watering amount").with_value_min(0).with_value_step(0.001),
            ];
        } else {
            exposes += [
                e::numeric("on_with_countdown", access::STATE_SET).with_unit("min").with_description("Turn on the sprinkler and start countdown").with_value_min(1).with_value_max(240).with_value_step(1),
                e::numeric("countdown_left", access::STATE).with_unit("min").with_description("Time left in the countdown").with_value_min(0).with_value_max(240).with_value_step(1),
                e::numeric("single_watering_duration", access::STATE).with_unit("s").with_description("Duration of last watering"),
                e::binary("flow_switch", access::STATE_SET, "ON", "OFF").with_description("Enables water flow measurement, and automatically turn off the sprinkler when flow is 0 for ~30s"),
                e::numeric("quantitative_watering", access::STATE_SET).with_unit("gal").with_description("Turn on the sprinkler with a set amount of water").with_value_min(1).with_value_max(10000).with_value_step(1),
                e::numeric("single_watering_amount", access::STATE).with_unit("gal").with_description("Quantity of last watering"),
                e::numeric("surplus_flow", access::STATE).with_unit("gal").with_description("Remaining amount"),
                e::numeric("water_current", access::STATE).with_unit("gal/min").with_description("Current water flow").with_value_min(0).with_value_step(0.001),
                e::numeric("water_total", access::STATE).with_unit("gal").with_description("Total watering amount").with_value_min(0).with_value_step(0.001),
            ];
        }
        exposes += [
            e::enum_("water_total_reset", access::STATE_SET, ["reset"]).with_description("Reset the stored watering amount to 0").with_category("config"),
            e::binary("fault", access::STATE, true, false).with_description("Indicates whether a fault was detected").with_category("diagnostic"),
            e::child_lock(),
            e::battery(),
        ];
        exposes
    },

    extend: [
        tuya::base(#{ time_start: "1970", query_on_configure: true, query_on_device_announce: true }),
        tuya::datapoints([
            [1, "state", "onOff"],
            [3, "status", #{ lookup: #{ "off": tuya::enum_(0), "on_auto": tuya::enum_(1), "button_locked": tuya::enum_(2), "on_manual_app": tuya::enum_(3), "on_manual_button": tuya::enum_(4) } }],
            [5, "countdown", "raw"],
            [6, "countdown_left", "raw"],
            [9, "water_current", "divideBy1000"],
            [11, "battery", "raw"],
            [15, "water_total", "divideBy1000"],
            [19, "fault", "fault"],
            [37, "weather_delay", #{ lookup: #{ "24h": tuya::enum_(0), "48h": tuya::enum_(1), "72h": tuya::enum_(2), "cancel": tuya::enum_(3) } }],
            [38, "normal_timer", "raw"],
            [42, "weather_switch", "onOff"],
            [47, "smart_irrigation", "onOff"],
            [101, "water_total_reset", #{ lookup: #{ "reset": true, "idle": false } }],
            [102, "quantitative_watering", "raw"],
            [103, "flow_switch", "onOff"],
            [104, "child_lock", "lockUnlock"],
            [105, "surplus_flow", "raw"],
            [106, "single_watering_duration", "raw"],
            [107, "refresh", "refresh"],
            [108, "single_watering_amount", "raw"],
            [109, "on_with_countdown", "raw"],
            [110, "quantitative_water_linkage", "onOff"],
        ]),
    ],
});
