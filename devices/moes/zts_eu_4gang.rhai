// Moes ZTS-EU_4gang — Wall touch light switch (4 gang)
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "ZTS-EU_4gang").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_1ozguk6x" },
    ],
    model: "ZTS-EU_4gang",
    vendor: "Moes",
    description: "Wall touch light switch (4 gang)",
    endpoints: #{ l1: 1, l2: 1, l3: 1, l4: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l2"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l3"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l4"),
        e::enum_("indicate_light", access::STATE_SET, ["off", "switch", "position", "freeze"]).with_description("Indicator light status"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]).with_description("Controls the behavior when the device is powered on"),
    ],

    from_zigbee: [tuya::fz_legacy_switch(), tuya::fz_moes_switch()],
    to_zigbee: [tuya::tz_legacy_switch_state(), tuya::tz_moes_switch()],

    extend: [
        tuya::base(#{ force_time_updates: true }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::for_endpoints([2], [zcl::bind("genOnOff", #{ endpoint: 2 })]),
        zcl::for_endpoints([3], [zcl::bind("genOnOff", #{ endpoint: 3 })]),
        zcl::for_endpoints([4], [zcl::bind("genOnOff", #{ endpoint: 4 })]),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
