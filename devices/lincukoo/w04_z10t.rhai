// Lincukoo W04-Z10T — Smart water leakage alarm sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lincukoo.ts, "W04-Z10T").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_vbgmewta" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_iunyuzwe" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_vbgmewta" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_iunyuzwe" },
    ],
    model: "W04-Z10T",
    vendor: "Lincukoo",
    description: "Smart water leakage alarm sensor",
    white_label: [
        #{ vendor: "Lincukoo", model: "W10-Z10T", description: "Smart water leakage alarm sensor", fingerprint: [#{ manufacturer_name: "_TZE284_iunyuzwe" }, #{ manufacturer_name: "_TZE2841000000_iunyuzwe" }] },
    ],

    exposes: |device, options| {
        let exposes = [
            e::enum_("alarm_status", access::STATE, ["normal", "alarm"]).with_description("device alarm status"),
            e::enum_("alarm_switch", access::STATE_SET, ["mute", "alarm"]).with_description("switch of the alarm"),
        ];
        if device.manufacturer_name in ["_TZE2841000000_iunyuzwe", "_TZE284_iunyuzwe"] {
            exposes += [
                e::enum_("battery_state", access::STATE, ["low", "middle", "high"]).with_description("battery state of the sensor").with_category("diagnostic"),
            ];
        } else {
            exposes += [
                e::enum_("alarm_ringtone", access::STATE_SET, ["ring1", "ring2", "ring3"]).with_description("Ringtone of the alarm"),
                e::battery(),
            ];
        }
        exposes
    },

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "alarm_status", #{ lookup: #{ "alarm": 0, "normal": 1 } }],
            [3, "battery_state", #{ lookup: #{ "low": tuya::enum_(0), "middle": tuya::enum_(1), "high": tuya::enum_(2) } }],
            [4, "battery", "raw"],
            [101, "alarm_switch", #{ lookup: #{ "mute": tuya::enum_(0), "alarm": tuya::enum_(1) } }],
            [102, "alarm_ringtone", #{ lookup: #{ "ring1": tuya::enum_(0), "ring2": tuya::enum_(1), "ring3": tuya::enum_(2) } }],
        ]),
    ],
});
