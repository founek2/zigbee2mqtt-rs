// NET2GRID N2G-SP — White Net2Grid power outlet switch with power meter
// Port of the zigbee-herdsman-converters definition (src/devices/net2grid.ts, "N2G-SP").

device(#{
    zigbee_model: ["SP31           ", "SP31"],
    model: "N2G-SP",
    vendor: "NET2GRID",
    description: "White Net2Grid power outlet switch with power meter",

    exposes: [
        e::switch_(),
        e::power(),
        e::energy(),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::on_off(), fz::metering()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 10 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 10 }),
        zcl::report("seMetering", "instantaneousDemand", 5, 3600, 1, #{ endpoint: 10 }),
        zcl::report("seMetering", "currentSummDelivered", 5, 3600, 257, #{ endpoint: 10 }),
        zcl::report("seMetering", "currentSummReceived", 5, 3600, 257, #{ endpoint: 10 }),
    ],
});
