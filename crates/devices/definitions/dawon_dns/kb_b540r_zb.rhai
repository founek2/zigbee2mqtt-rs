// Dawon DNS KB-B540R-ZB — IOT smart plug 16A
// Port of the zigbee-herdsman-converters definition (src/devices/dawon_dns.ts, "KB-B540R-ZB").

device(#{
    zigbee_model: ["KB-B540R-ZB"],
    model: "KB-B540R-ZB",
    vendor: "Dawon DNS",
    description: "IOT smart plug 16A",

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
        reporting::on_off(#{ endpoint: 1 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
        reporting::instantaneous_demand(#{ endpoint: 1 }),
        reporting::current_summ_delivered(#{ endpoint: 1, min: 10, max: 3600, change: 5 }),
    ],
});
