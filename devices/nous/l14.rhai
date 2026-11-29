// Nous L14 — Smart water valve
// Port of the zigbee-herdsman-converters definition "NAS-WV03B" (NEO, src/devices/neo.ts); L14 is its
// whitelabel identified by the manufacturer name `tuya.whitelabel("Nous", "L14", ..., ["_TZE204_nnhwcvbk", "_TZE284_nnhwcvbk"])`.
// Not ported: `queryOnDeviceAnnounce` (a dataQuery when the device announces itself).

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_nnhwcvbk" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_nnhwcvbk" },
    ],
    model: "L14",
    vendor: "Nous",
    description: "Smart water valve",
    ota: true,
    extend: [
        // timeStart 1970 confirmed on _TZE284_nnhwcvbk
        tuya::base(#{ time_start: "1970", query_on_configure: true }),
        tuya::datapoints([
            [1, "state", "onOff"],
            [3, "status", #{ lookup: #{ off: tuya::enum_(0), on_auto: tuya::enum_(1), button_locked: tuya::enum_(2), on_manual_app: tuya::enum_(3), on_manual_button: tuya::enum_(4) } }],
            [5, "countdown", "raw"],  // (time)
            [6, "countdown_left", "raw"],
            [9, "water_current", "divideBy1000"],
            [11, "battery", "raw"],  // (battery_percentage)
            [15, "water_total", "divideBy1000"],
            [19, "fault", "fault"],
            [37, "weather_delay", #{ lookup: #{ "24h": tuya::enum_(0), "48h": tuya::enum_(1), "72h": tuya::enum_(2), cancel: tuya::enum_(3) } }],
            [38, "normal_timer", "raw"],  // string needs reverse-engineering
            [42, "weather_switch", "onOff"],  // (switch)
            [47, "smart_irrigation", "onOff"],  // (switch_enabled)
            [101, "water_total_reset", #{ lookup: #{ reset: true, idle: false } }],  // (total_flow_reset_switch)
            [102, "quantitative_watering", "raw"],
            [103, "flow_switch", "onOff"],  // (current_switch)
            [104, "child_lock", "lockUnlock"],
            [105, "surplus_flow", "raw"],
            [106, "single_watering_duration", "raw"],  // (single_watering_time)
            [107, "refresh", "refresh"],  // (ui_refresh)
            [108, "single_watering_amount", "raw"],
            [109, "on_with_countdown", "raw"],  // (valve_opening_time)
            [110, "quantitative_water_linkage", "onOff"],
        ]),
    ],
    device_exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::enum_("status", access::STATE, ["off", "on_auto", "button_locked", "on_manual_app", "on_manual_button"]).with_description("Status"),
        e::enum_("refresh", access::STATE_SET, ["refresh"]).with_description("Refresh the device status").with_category("config"),
        e::numeric("countdown", access::STATE_SET).with_unit("min").with_value_min(1).with_value_max(240).with_value_step(1).with_description("Turn off the sprinkler after set duration (one time action)"),
        // missing datapoint on _TZE204_4fblxpma
        e::unless_manufacturer(e::numeric("on_with_countdown", access::STATE_SET).with_unit("min").with_value_min(1).with_value_max(240).with_value_step(1).with_description("Turn on the sprinkler and start countdown"), ["_TZE204_4fblxpma", "_TZE284_4fblxpma"]),
        e::numeric("countdown_left", access::STATE).with_unit("min").with_value_min(0).with_value_max(240).with_value_step(1).with_description("Time left in the countdown"),
        e::numeric("single_watering_duration", access::STATE).with_unit("s").with_description("Duration of last watering"),
        e::binary("flow_switch", access::STATE_SET, "ON", "OFF").with_description("Enables water flow measurement, and automatically turn off the sprinkler when flow is 0 for ~30s"),
        // liters on _TZE204_z7a2jmyy (and herdsman's dummy device), gallons by default
        e::if_manufacturer([
            e::numeric("quantitative_watering", access::STATE_SET).with_unit("L").with_value_min(1).with_value_max(10000).with_value_step(1).with_description("Turn on the sprinkler with a set amount of water"),
            e::numeric("single_watering_amount", access::STATE).with_unit("L").with_description("Quantity of last watering"),
            e::numeric("surplus_flow", access::STATE).with_unit("L").with_description("Remaining amount"),
            e::numeric("water_current", access::STATE).with_unit("L/min").with_value_min(0).with_value_step(0.001).with_description("Current water flow"),
            e::numeric("water_total", access::STATE).with_unit("L").with_value_min(0).with_value_step(0.001).with_description("Total watering amount"),
        ], ["_TZE204_z7a2jmyy", "_TZE284_z7a2jmyy"]),
        e::unless_manufacturer([
            e::numeric("quantitative_watering", access::STATE_SET).with_unit("gal").with_value_min(1).with_value_max(10000).with_value_step(1).with_description("Turn on the sprinkler with a set amount of water"),
            e::numeric("single_watering_amount", access::STATE).with_unit("gal").with_description("Quantity of last watering"),
            e::numeric("surplus_flow", access::STATE).with_unit("gal").with_description("Remaining amount"),
            e::numeric("water_current", access::STATE).with_unit("gal/min").with_value_min(0).with_value_step(0.001).with_description("Current water flow"),
            e::numeric("water_total", access::STATE).with_unit("gal").with_value_min(0).with_value_step(0.001).with_description("Total watering amount"),
        ], ["_TZE204_z7a2jmyy", "_TZE284_z7a2jmyy"], #{ dummy: false }),
        e::enum_("water_total_reset", access::STATE_SET, ["reset"]).with_description("Reset the stored watering amount to 0").with_category("config"),
        e::binary("fault", access::STATE, true, false).with_description("Indicates whether a fault was detected").with_category("diagnostic"),
        e::binary("child_lock", access::STATE_SET, "LOCK", "UNLOCK").with_description("Enables/disables physical input on the device"),
        e::numeric("battery", access::STATE).with_unit("%").with_value_min(0).with_value_max(100).with_description("Remaining battery in %, can take up to 24 hours before reported").with_category("diagnostic"),
    ],
});
