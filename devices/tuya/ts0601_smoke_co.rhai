// Tuya TS0601_smoke_co — Dual smoke CO sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_smoke_co").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_6ycgarab" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_aoah6bv8" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_6ycgarab" },
    ],
    model: "TS0601_smoke_co",
    vendor: "Tuya",
    description: "Dual smoke CO sensor",
    white_label: [
        #{ vendor: "Moes", model: "JKD-513COM-Z", description: "Dual smoke & CO alarm", fingerprint: [#{ manufacturer_name: "_TZE284_aoah6bv8" }] },
    ],

    exposes: [
        e::smoke(),
        e::enum_("smoke_state", access::STATE, ["alarm", "none", "detecting", "unknown"]).with_label("Smoke sensor status").with_description("Possible states: alarm, none, detecting, unknown"),
        e::enum_("alarm_volume", access::STATE_SET, ["mute", "low", "medium", "high"]).with_description("Alarm volume"),
        e::battery(),
        e::binary("silence", access::STATE_SET, true, false).with_description("Silence the alarm"),
        e::binary("alarm_switch", access::STATE_SET, true, false).with_description("Disable the alarm"),
        e::carbon_monoxide(),
    ],

    extend: [
        tuya::base(#{ bind_basic_on_configure: true, query_on_device_announce: true, query_on_configure: true, force_time_updates: true }),
        tuya::datapoints([
            [1, (), #{ from: |v, meta| {
                let s = switch v { 0 => "alarm", 1 => "none", 2 => "detecting", 3 => "unknown",
                    _ => throw "Cannot read properties of undefined (reading '0')" };
                #{ smoke: s == "alarm", smoke_state: s }
            } }],
            [5, "alarm_volume", #{ lookup: #{ "low": tuya::enum_(0), "medium": tuya::enum_(1), "high": tuya::enum_(2), "mute": tuya::enum_(3) } }],
            [15, "battery", "raw"],
            [16, "silence", "raw"],
            [17, "alarm_switch", "raw"],
            [18, "carbon_monoxide", "trueFalseEnum0"],
        ]),
    ],
});
