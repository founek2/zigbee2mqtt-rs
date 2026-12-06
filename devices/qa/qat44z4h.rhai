// QA QAT44Z4H — 4 channel wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/qa.ts, "QAT44Z4H").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_kyzjsjo3" },
    ],
    model: "QAT44Z4H",
    vendor: "QA",
    description: "4 channel wall switch",
    endpoints: #{ l1: 1, l2: 1, l3: 1, l4: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l2"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l3"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l4"),
    ],

    from_zigbee: [tuya::fz_legacy_switch()],
    to_zigbee: [tuya::tz_legacy_switch_state()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
