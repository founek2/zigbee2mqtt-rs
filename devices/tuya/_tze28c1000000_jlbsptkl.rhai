// Tuya _TZE28C1000000_jlbsptkl — Human sresence sensor 1-gang smart switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "_TZE28C1000000_jlbsptkl").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_jlbsptkl" },
    ],
    model: "_TZE28C1000000_jlbsptkl",
    vendor: "Tuya",
    description: "Human sresence sensor 1-gang smart switch",

    exposes: [
        e::enum_("presence_state", access::STATE, ["none", "presence"]).with_description("Presence Status"),
        e::switch_(),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Switch 1 Countdown").with_value_min(0).with_value_max(43200).with_value_step(1),
        e::enum_("relay_status", access::STATE_SET, ["off", "on", "memory"]).with_description("Power-on Status"),
        e::enum_("light_mode", access::STATE_SET, ["relay", "none", "pos"]).with_description("Indicator Light Status"),
        e::numeric("delays_time", access::STATE_SET).with_unit("s").with_description("Unoccupied Delay Time").with_value_min(3).with_value_max(3600).with_value_step(1),
        e::numeric("sensitivity", access::STATE_SET).with_description("Trigger Sensitivity").with_value_min(1).with_value_max(10).with_value_step(1),
        e::enum_("turn_on_light_for_person", access::STATE_SET, ["none", "all"]).with_description("Turn On Light When Human Detected"),
        e::enum_("turn_off_light_for_person", access::STATE_SET, ["none", "all"]).with_description("Turn Off Light When Human Not Detected"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [7, "countdown", "raw"],
            [14, "relay_status", #{ lookup: #{ "off": tuya::enum_(0), "on": tuya::enum_(1), "memory": tuya::enum_(2) } }],
            [15, "light_mode", #{ lookup: #{ "relay": tuya::enum_(0), "none": tuya::enum_(1), "pos": tuya::enum_(2) } }],
            [101, "presence_state", #{ lookup: #{ "none": tuya::enum_(0), "presence": tuya::enum_(1) } }],
            [102, "delays_time", "raw"],
            [103, "turn_on_light_for_person", #{ lookup: #{ "none": tuya::enum_(0), "all": tuya::enum_(1) } }],
            [104, "sensitivity", "raw"],
            [105, "turn_off_light_for_person", #{ lookup: #{ "none": tuya::enum_(0), "all": tuya::enum_(1) } }],
        ]),
    ],
});
