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
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 1 }),
        zcl::report("seMetering", "instantaneousDemand", 5, 3600, 1, #{ endpoint: 1 }),
    ],
});
