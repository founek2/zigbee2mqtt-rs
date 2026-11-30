// Honyar U2-86K21ND10-ZD — 2 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/honyar.ts, "U2-86K21ND10-ZD").

device(#{
    zigbee_model: ["HY0096"],
    model: "U2-86K21ND10-ZD",
    vendor: "Honyar",
    description: "2 gang switch",
    disable_default_response: true,
    endpoints: #{ left: 1, right: 2 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("left"),
        e::switch_().with_endpoint("right"),
    ],

    from_zigbee: [fz::on_off()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 2 }),
    ],
});
