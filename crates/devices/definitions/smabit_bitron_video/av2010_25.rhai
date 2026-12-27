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
        reporting::instantaneous_demand(#{ endpoint: 1 }),
        reporting::current_summ_delivered(#{ endpoint: 1 }),
        zcl::optional(reporting::current_summ_received(#{ endpoint: 1 })),
        zcl::save_attributes("seMetering", #{ divisor: 10000, multiplier: 1 }, #{ endpoint: 1 }),
    ],
});
