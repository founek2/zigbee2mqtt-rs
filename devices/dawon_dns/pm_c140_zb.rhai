// Dawon DNS PM-C140-ZB — IOT remote control smart buried-type outlet
// Port of the zigbee-herdsman-converters definition (src/devices/dawon_dns.ts, "PM-C140-ZB").

device(#{
    zigbee_model: ["PM-C140-ZB"],
    model: "PM-C140-ZB",
    vendor: "Dawon DNS",
    description: "IOT remote control smart buried-type outlet",

    exposes: [
        e::switch_(),
        e::power().with_access(access::STATE_GET),
        e::energy().with_access(access::STATE_GET),
    ],

    from_zigbee: [fz::on_off(), fz::metering()],
    to_zigbee: [tz::on_off(), tz::metering_power(), tz::currentsummdelivered()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 1 }),
        zcl::report("seMetering", "instantaneousDemand", 5, 3600, 1, #{ endpoint: 1 }),
        zcl::report("seMetering", "currentSummDelivered", 10, 3600, 5, #{ endpoint: 1 }),
    ],
});
