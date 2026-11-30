// WETEN PCI E — Remote Control PCI E Card for PC
// Port of the zigbee-herdsman-converters definition (src/devices/weten.ts, "PCI E").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_6fk3gewc" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_6fk3gewc" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_6fk3gewc" },
    ],
    model: "PCI E",
    vendor: "WETEN",
    description: "Remote Control PCI E Card for PC",
    white_label: [
        #{ vendor: "Weten", model: "Tuya PRO" },
    ],

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::enum_("restart_mode", access::STATE_SET, ["restart", "force restart", "–"]).with_description("Restart Mode"),
        e::binary("rf_pairing", access::STATE_SET, "ON", "OFF").with_description("Enables/disables RF 433 remote pairing mode").with_category("config"),
        e::binary("rf_remote_control", access::STATE_SET, "ON", "OFF").with_description("Enables/disables RF 433 remote control").with_category("config"),
        e::binary("buzzer_feedback", access::STATE_SET, "ON", "OFF").with_description("Enable buzzer feedback.").with_category("config"),
        e::enum_("power_on_behavior", access::STATE_SET, ["on", "off"]).with_description("Power On Behavior").with_category("config"),
        e::child_lock().with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [101, "restart_mode", #{ lookup: #{ "restart": tuya::enum_(0), "force restart": tuya::enum_(1), "–": tuya::enum_(2) } }],
            [102, "rf_remote_control", #{ lookup: #{ "ON": tuya::enum_(0), "OFF": tuya::enum_(1) } }],
            [103, "rf_pairing", "onOff"],
            [104, "buzzer_feedback", "onOff"],
            [105, "power_on_behavior", #{ lookup: #{ "off": tuya::enum_(0), "on": tuya::enum_(1) } }],
            [106, "child_lock", "lockUnlock"],
        ]),
    ],
});
