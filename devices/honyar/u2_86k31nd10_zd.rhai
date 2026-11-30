// Honyar U2-86K31ND10-ZD — 3 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/honyar.ts, "U2-86K31ND10-ZD").

device(#{
    zigbee_model: ["HY0097"],
    model: "U2-86K31ND10-ZD",
    vendor: "Honyar",
    description: "3 gang switch",
    disable_default_response: true,
    endpoints: #{ left: 1, center: 2, right: 3 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("left"),
        e::switch_().with_endpoint("right"),
        e::switch_().with_endpoint("center"),
    ],

    from_zigbee: [fz::on_off()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 3 }),
    ],
});
