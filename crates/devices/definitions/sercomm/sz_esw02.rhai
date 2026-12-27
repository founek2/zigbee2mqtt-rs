// Sercomm SZ-ESW02 — Telstra smart plug 2
// Port of the zigbee-herdsman-converters definition (src/devices/sercomm.ts, "SZ-ESW02").

device(#{
    zigbee_model: ["SZ-ESW02"],
    model: "SZ-ESW02",
    vendor: "Sercomm",
    description: "Telstra smart plug 2",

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
