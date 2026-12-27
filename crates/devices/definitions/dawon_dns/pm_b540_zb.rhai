// Dawon DNS PM-B540-ZB — IOT smart plug 16A
// Port of the zigbee-herdsman-converters definition (src/devices/dawon_dns.ts, "PM-B540-ZB").

device(#{
    zigbee_model: ["PM-B540-ZB"],
    model: "PM-B540-ZB",
    vendor: "Dawon DNS",
    description: "IOT smart plug 16A",

    exposes: [
        e::device_temperature(),
        e::switch_(),
        e::power().with_access(access::STATE_GET),
        e::energy().with_access(access::STATE_GET),
    ],

    from_zigbee: [fz::device_temperature(), fz::on_off(), fz::metering()],
    to_zigbee: [tz::on_off(), tz::metering_power(), tz::currentsummdelivered()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::bind("genDeviceTempCfg", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
        reporting::instantaneous_demand(#{ endpoint: 1 }),
        reporting::current_summ_delivered(#{ endpoint: 1, min: 10, max: 3600, change: 5 }),
        reporting::device_temperature(#{ endpoint: 1 }),
        zcl::set_power_source_when_unknown("Mains (single phase)"),
    ],
});
