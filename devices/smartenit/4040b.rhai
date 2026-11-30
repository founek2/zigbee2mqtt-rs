// Smartenit 4040B — Wireless metering 30A dual-load switch/controller
// Port of the zigbee-herdsman-converters definition (src/devices/smartenit.ts, "4040B").

device(#{
    zigbee_model: ["ZBMLC30"],
    model: "4040B",
    vendor: "Smartenit",
    description: "Wireless metering 30A dual-load switch/controller",
    endpoints: #{ l1: 1, l2: 2 },

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::power(),
        e::energy(),
    ],

    from_zigbee: [fz::on_off(), fz::metering()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("seMetering", #{ endpoint: 2 }),
        zcl::save_attributes("seMetering", #{ divisor: 100000, multiplier: 1 }, #{ endpoint: 2 }),
    ],
});
