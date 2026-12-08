// Tuya TS0001_fingerbot — Zigbee fingerbot plus
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0001_fingerbot").
//
// Deliberate difference: firmware 1.3.3 reports datapoint 105 as 1 with a good battery and 0 with
// an empty one, not as a percentage (zigbee2mqtt issue #33793: herdsman shows "battery: 1").
// On that firmware it is published as `battery_low` (exposed in place of `battery`).

device(#{
    fingerprint: [
        #{ model_id: "TS0001", manufacturer_name: "_TZ3210_dse8ogfy" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3210_j4pdtz9v" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3210_7vgttna6" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3210_a04acm9s" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3210_cm9mbpr1" },
    ],
    model: "TS0001_fingerbot",
    vendor: "Tuya",
    description: "Zigbee fingerbot plus",
    white_label: [
        #{ vendor: "Adaprox", model: "TS0001_fingerbot_1", description: "Zigbee fingerbot plus", fingerprint: [#{ manufacturer_name: "_TZ3210_dse8ogfy" }] },
    ],

    device_exposes: [
        e::switch_(),
        e::unless_sw_build(e::battery(), ["1.3.3"]),
        e::if_sw_build(e::battery_low(), ["1.3.3"], #{ dummy: false }),
        e::enum_("mode", access::STATE_SET, ["click", "switch", "program"]).with_description("Working mode"),
        e::numeric("lower", access::STATE_SET).with_unit("%").with_description("Down movement limit").with_value_min(50).with_value_max(100).with_value_step(1),
        e::numeric("upper", access::STATE_SET).with_unit("%").with_description("Up movement limit").with_value_min(0).with_value_max(50).with_value_step(1),
        e::numeric("delay", access::STATE_SET).with_unit("s").with_description("Sustain time").with_value_min(0).with_value_max(10).with_value_step(1),
        e::binary("reverse", access::STATE_SET, "ON", "OFF").with_description("Reverse"),
        e::binary("touch", access::STATE_SET, "ON", "OFF").with_description("Touch control"),
    ],

    from_zigbee: [fz::on_off()],
    to_zigbee: [tz::on_off()],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [101, "mode", #{ lookup: #{ "click": tuya::enum_(0), "switch": tuya::enum_(1), "program": tuya::enum_(2) } }],
            [102, "lower", "raw"],
            [103, "delay", "raw"],
            [104, "reverse", #{ lookup: #{ "ON": tuya::enum_(1), "OFF": tuya::enum_(0) } }],
            [105, (), #{ from: |v, meta| if meta.device.sw_build_id == "1.3.3" { #{ battery_low: v == 0 } } else { #{ battery: v } } }],
            [106, "upper", "raw"],
            [107, "touch", #{ lookup: #{ "ON": true, "OFF": false } }],
            [109, "program", "raw"],
        ], #{ send_command: "sendData" }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
