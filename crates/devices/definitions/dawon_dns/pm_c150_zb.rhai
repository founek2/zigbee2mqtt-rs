// Dawon DNS PM-C150-ZB — IOT remote control smart buried-type 16A outlet
// Port of the zigbee-herdsman-converters definition (src/devices/dawon_dns.ts, "PM-C150-ZB").

device(#{
    zigbee_model: ["PM-C150-ZB"],
    model: "PM-C150-ZB",
    vendor: "Dawon DNS",
    description: "IOT remote control smart buried-type 16A outlet",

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
