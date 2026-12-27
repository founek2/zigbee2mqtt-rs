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
        reporting::on_off(#{ endpoint: 1 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
        reporting::instantaneous_demand(#{ endpoint: 1 }),
    ],
});
