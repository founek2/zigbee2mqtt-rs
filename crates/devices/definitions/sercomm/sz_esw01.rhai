// Sercomm SZ-ESW01 — Telstra smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/sercomm.ts, "SZ-ESW01").

device(#{
    zigbee_model: ["SZ-ESW01"],
    model: "SZ-ESW01",
    vendor: "Sercomm",
    description: "Telstra smart plug",

    exposes: [
        e::switch_(),
        e::power(),
    ],

    from_zigbee: [fz::on_off(), fz::metering()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::instantaneous_demand(#{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 1000000, multiplier: 1 }, #{ endpoint: 1 }),
    ],
});
