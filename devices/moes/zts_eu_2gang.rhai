// Moes ZTS-EU_2gang — Wall touch light switch (2 gang)
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "ZTS-EU_2gang").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_g1ib5ldv" },
    ],
    model: "ZTS-EU_2gang",
    vendor: "Moes",
    description: "Wall touch light switch (2 gang)",
    endpoints: #{ l1: 1, l2: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l2"),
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
        zcl::set_power_source("Mains (single phase)"),
    ],
});
