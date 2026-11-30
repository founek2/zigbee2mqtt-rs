// Lincukoo SZW08 — Smart water leakage/lack alarm sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lincukoo.ts, "SZW08").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_ajhu0zqb" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_ajhu0zqb" },
    ],
    model: "SZW08",
    vendor: "Lincukoo",
    description: "Smart water leakage/lack alarm sensor",

    exposes: [
        e::enum_("alarm_status", access::STATE, ["normal", "alarm"]).with_description("device alarm status"),
        e::enum_("mode", access::STATE_SET, ["leakage", "shortage"]).with_description("work mode of the alarm"),
        e::enum_("alarm_ringtone", access::STATE_SET, ["mute", "ring1", "ring2", "ring3"]).with_description("Ringtone of the alarm"),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [4, "battery", "raw"],
            [102, "alarm_status", #{ lookup: #{ "normal": 0, "alarm": 1 } }],
            [103, "alarm_ringtone", #{ lookup: #{ "mute": tuya::enum_(0), "ring1": tuya::enum_(1), "ring2": tuya::enum_(2), "ring3": tuya::enum_(3) } }],
            [101, "mode", #{ lookup: #{ "leakage": tuya::enum_(0), "shortage": tuya::enum_(1) } }],
        ]),
    ],
});
