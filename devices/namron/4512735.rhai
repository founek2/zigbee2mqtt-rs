// Namron 4512735 — Multiprise with 4 AC outlets and 2 USB super charging ports (16A)
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512735").

device(#{
    zigbee_model: ["4512735"],
    model: "4512735",
    vendor: "Namron",
    description: "Multiprise with 4 AC outlets and 2 USB super charging ports (16A)",
    endpoints: #{ l1: 1, l2: 2, l3: 3, l4: 4, l5: 5 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::switch_().with_endpoint("l3"),
        e::switch_().with_endpoint("l4"),
        e::switch_().with_endpoint("l5"),
    ],

    from_zigbee: [fz::on_off()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
        zcl::bind("genOnOff", #{ endpoint: 5 }),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
