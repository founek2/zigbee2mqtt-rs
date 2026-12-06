// Zemismart TB26-4 — 4-gang smart wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/zemismart.ts, "TB26-4").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_1n2kyphz" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_shkxsgis" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_shkxsgis" },
    ],
    model: "TB26-4",
    vendor: "Zemismart",
    description: "4-gang smart wall switch",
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
        zcl::for_endpoints([2], [zcl::bind("genOnOff", #{ endpoint: 2 })]),
        zcl::for_endpoints([3], [zcl::bind("genOnOff", #{ endpoint: 3 })]),
        zcl::for_endpoints([4], [zcl::bind("genOnOff", #{ endpoint: 4 })]),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
