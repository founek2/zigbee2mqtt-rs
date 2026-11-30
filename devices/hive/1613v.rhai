// Hive 1613V — Active plug
// Port of the zigbee-herdsman-converters definition (src/devices/hive.ts, "1613V").

device(#{
    zigbee_model: ["SLP2", "SLP2b", "SLP2c", "SLP3"],
    model: "1613V",
    vendor: "Hive",
    description: "Active plug",

    exposes: [
        e::switch_(),
        e::power(),
        e::energy(),
    ],

    from_zigbee: [fz::on_off(), fz::metering()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 9 }),
        zcl::bind("seMetering", #{ endpoint: 9 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 9 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 9 }),
        zcl::report("seMetering", "instantaneousDemand", 5, 3600, 1, #{ endpoint: 9 }),
        zcl::report("seMetering", "currentSummDelivered", 5, 3600, 257, #{ endpoint: 9 }),
    ],
});
