// GE 45856GE — In-wall smart switch
// Port of the zigbee-herdsman-converters definition (src/devices/ge.ts, "45856GE").

device(#{
    zigbee_model: ["45856"],
    model: "45856GE",
    vendor: "GE",
    description: "In-wall smart switch",

    exposes: [
        e::switch_(),
        e::energy(),
        e::power(),
    ],

    from_zigbee: [fz::on_off(), fz::metering()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("seMetering", "instantaneousDemand", 5, 3600, 1, #{ endpoint: 1 }),
        zcl::report("seMetering", "currentSummDelivered", 5, 3600, 257, #{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 10000, multiplier: 1 }, #{ endpoint: 1 }),
    ],
});
