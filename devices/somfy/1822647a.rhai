// Somfy 1822647A — Zigbee smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/somfy.ts, "1822647A").

device(#{
    zigbee_model: ["1822647"],
    model: "1822647A",
    vendor: "Somfy",
    description: "Zigbee smart plug",

    exposes: [
        e::switch_(),
        e::power(),
        e::energy(),
    ],

    from_zigbee: [fz::on_off(), fz::metering()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 12 }),
        zcl::bind("genIdentify", #{ endpoint: 12 }),
        zcl::bind("genOnOff", #{ endpoint: 12 }),
        zcl::bind("seMetering", #{ endpoint: 12 }),
        zcl::report("genOnOff", "onOff", 1, 3600, 0, #{ endpoint: 12 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 12 }),
        zcl::report("seMetering", "instantaneousDemand", 5, 3600, 1, #{ endpoint: 12 }),
        zcl::report("seMetering", "currentSummDelivered", 5, 3600, 257, #{ endpoint: 12 }),
        zcl::report("seMetering", "currentSummReceived", 5, 3600, 257, #{ endpoint: 12 }),
    ],
});
