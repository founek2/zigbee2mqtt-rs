// Plugwise 160-01 — Plug power socket on/off with power consumption monitoring
// Port of the zigbee-herdsman-converters definition (src/devices/plugwise.ts, "160-01").

device(#{
    zigbee_model: ["160-01"],
    model: "160-01",
    vendor: "Plugwise",
    description: "Plug power socket on/off with power consumption monitoring",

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
