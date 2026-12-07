// Tuya ZY-N1 — Sound level sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZY-N1").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_r6kfl9ta" },
    ],
    model: "ZY-N1",
    vendor: "Tuya",
    description: "Sound level sensor",

    exposes: [
        e::numeric("noise", access::STATE).with_unit("dB").with_description("Measured sound level, reported according to report_threshold"),
        e::binary("noise_detected", access::STATE, true, false).with_description("Noise above noise_upper_limit detected (respects noise_delay and noise_hold_time)"),
        e::enum_("noise_status", access::STATE, ["no_noise", "noise_normal", "noise"]).with_description("Current level: below noise_lower_limit, between the limits, or above noise_upper_limit"),
        e::enum_("noise_state", access::STATE, ["noise", "no_noise", "noise_2min", "noise_5min", "no_noise_2min", "no_noise_5min", "no_noise_10min", "noise_normal", "noise_normal_2min", "noise_normal_5min"]).with_description("Debounced noise state including its duration"),
        e::enum_("report_mode", access::STATE_SET, ["collect_noise_floor", "realtime", "threshold"]).with_description("collect_noise_floor: measures for collect_time, then sets noise_lower_limit to the maximum + 1 dB; realtime: reports every second for collect_time. Both switch back to threshold afterwards"),
        e::numeric("noise_lower_limit", access::STATE_SET).with_unit("dB").with_description("Below this level the status is no_noise").with_value_min(0).with_value_max(60).with_value_step(1),
        e::numeric("noise_upper_limit", access::STATE_SET).with_unit("dB").with_description("Above this level the status is noise (labelled 'Min Sound Threshold' in the Tuya app)").with_value_min(10).with_value_max(100).with_value_step(1),
        e::numeric("collect_time", access::STATE_SET).with_unit("s").with_description("Duration of the collect_noise_floor and realtime modes").with_value_min(0).with_value_max(100).with_value_step(1),
        e::numeric("noise_hold_time", access::STATE_SET).with_unit("s").with_description("How long noise is held after the level drops").with_value_min(0).with_value_max(300).with_value_step(1),
        e::numeric("noise_delay", access::STATE_SET).with_unit("s").with_description("How long the level must stay above noise_upper_limit before noise is reported").with_value_min(0).with_value_max(300).with_value_step(1),
        e::enum_("report_threshold", access::STATE_SET, ["1_db", "3_db", "5_db", "10_db", "20_db", "no_report"]).with_description("Report the sound level when it changes by this amount. With no_report (default) it is only sent on query"),
        e::binary("indicator", access::STATE_SET, "ON", "OFF").with_description("LED indicator"),
    ],

    extend: [
        tuya::base(#{ query_on_configure: true }),
        tuya::datapoints([
            [1, "noise", "raw"],
            [8, "noise_status", #{ lookup: #{ "no_noise": tuya::enum_(0), "noise_normal": tuya::enum_(1), "noise": tuya::enum_(2) } }],
            [13, "report_mode", #{ lookup: #{ "collect_noise_floor": tuya::enum_(0), "realtime": tuya::enum_(1), "threshold": tuya::enum_(2) } }],
            [16, "noise_lower_limit", "raw"],
            [18, "collect_time", "raw"],
            [20, "noise_upper_limit", "raw"],
            [22, "noise_hold_time", "raw"],
            [23, "indicator", "onOff"],
            [101, (), #{ from: |v, meta| {
                let states = ["noise", "no_noise", "noise_2min", "noise_5min", "no_noise_2min", "no_noise_5min",
                    "no_noise_10min", "noise_normal", "noise_normal_2min", "noise_normal_5min"];
                let result = #{ noise_detected: v in [0, 2, 3] };
                if type_of(v) == "i64" && v >= 0 && v < states.len() { result.noise_state = states[v]; }
                result
            } }],
            [102, "report_threshold", #{ lookup: #{ "1_db": tuya::enum_(0), "3_db": tuya::enum_(1), "5_db": tuya::enum_(2), "10_db": tuya::enum_(3), "20_db": tuya::enum_(4), "no_report": tuya::enum_(5) } }],
            [103, "noise_delay", "raw"],
        ]),
    ],
});
