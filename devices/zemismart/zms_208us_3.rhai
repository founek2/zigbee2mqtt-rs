// Zemismart ZMS-208US-3 — Smart screen switch 3 gang
// Port of the zigbee-herdsman-converters definition (src/devices/zemismart.ts, "ZMS-208US-3").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_xvywzhmi" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_xvywzhmi" },
    ],
    model: "ZMS-208US-3",
    vendor: "Zemismart",
    description: "Smart screen switch 3 gang",
    endpoints: #{ l1: 1, l2: 1, l3: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_(),
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::switch_().with_endpoint("l3"),
        e::child_lock(),
        e::text("name", access::STATE_SET).with_description("Name for Switch 1").with_endpoint("l1"),
        e::text("name", access::STATE_SET).with_description("Name for Switch 2").with_endpoint("l2"),
        e::text("name", access::STATE_SET).with_description("Name for Switch 3").with_endpoint("l3"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Countdown for Switch 1").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l1"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Countdown for Switch 2").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l2"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Countdown for Switch 3").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l3"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_l1", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [2, "state_l2", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [3, "state_l3", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [7, "countdown_l1", "raw"],
            [8, "countdown_l2", "raw"],
            [9, "countdown_l3", "raw"],
            [13, "state", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [24, "test_bit", "raw"],
            [101, "child_lock", "lockUnlock"],
            [105, "name_l1", #{ utf8_bytes: 12 }],
            [106, "name_l2", #{ utf8_bytes: 12 }],
            [107, "name_l3", #{ utf8_bytes: 12 }],
        ]),
    ],
});
