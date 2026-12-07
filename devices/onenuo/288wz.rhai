// ONENUO 288WZ — Smoke detector
// Port of the zigbee-herdsman-converters definition (src/devices/onenuo.ts, "288WZ").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_kgaxpvxr" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_n4ttsck2" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_n4ttsck2" },
    ],
    model: "288WZ",
    vendor: "ONENUO",
    description: "Smoke detector",

    exposes: [
        e::smoke(),
        e::battery(),
        e::binary("silence", access::STATE_SET, true, false).with_description("Silence the alarm"),
        e::enum_("self_test_result", access::STATE, ["checking", "success", "failure", "others"]).with_description("Result of the self-test"),
        e::enum_("smoke_state", access::STATE, ["alarm", "normal", "detecting", "unknown"]).with_description("Possible states: alarm, normal, detecting, unknown"),
        e::enum_("sensitivity", access::STATE_SET, ["low", "medium", "high"]).with_description("Smoke detection sensitivity"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, (), #{ from: |v, meta| {
                let s = switch v { 0 => "alarm", 1 => "normal", 2 => "detecting", 3 => "unknown",
                    _ => throw "Cannot read properties of undefined (reading '0')" };
                #{ smoke: s == "alarm", smoke_state: s }
            } }],
            [15, "battery", "raw"],
            [16, "silence", "raw"],
            [101, "self_test_result", #{ lookup: #{ "failure": false, "success": true } }],
            [102, "sensitivity", #{ lookup: #{ "low": tuya::enum_(0), "medium": tuya::enum_(1), "high": tuya::enum_(2) } }],
        ]),
    ],
});
