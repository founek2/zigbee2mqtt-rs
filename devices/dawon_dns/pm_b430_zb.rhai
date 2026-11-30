// Dawon DNS PM-B430-ZB — IOT smart plug 10A
// Port of the zigbee-herdsman-converters definition (src/devices/dawon_dns.ts, "PM-B430-ZB").

device(#{
    zigbee_model: ["PM-B430-ZB"],
    model: "PM-B430-ZB",
    vendor: "Dawon DNS",
    description: "IOT smart plug 10A",

    exposes: [
        e::switch_(),
        e::power(),
        e::energy(),
    ],

    from_zigbee: [fz::on_off(), fz::metering()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 1 }),
        zcl::report("seMetering", "instantaneousDemand", 5, 3600, 1, #{ endpoint: 1 }),
    ],
});
