// SMaBiT (Bitron Video) AV2010/25 — Wireless socket with metering
// Port of the zigbee-herdsman-converters definition (src/devices/bitron.ts, "AV2010/25").

device(#{
    zigbee_model: ["AV2010/25", "902010/25"],
    model: "AV2010/25",
    vendor: "SMaBiT (Bitron Video)",
    description: "Wireless socket with metering",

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
        zcl::report("seMetering", "instantaneousDemand", 5, 3600, 1, #{ endpoint: 1 }),
        zcl::report("seMetering", "currentSummDelivered", 5, 3600, 257, #{ endpoint: 1 }),
        zcl::optional(zcl::report("seMetering", "currentSummReceived", 5, 3600, 257, #{ endpoint: 1 })),
        zcl::save_attributes("seMetering", #{ divisor: 10000, multiplier: 1 }, #{ endpoint: 1 }),
    ],
});
