// Meazon MEAZON_BIZY_PLUG — Bizy plug meter
// Port of the zigbee-herdsman-converters definition (src/devices/meazon.ts, "MEAZON_BIZY_PLUG").

import "local";

device(#{
    zigbee_model: ["101.301.001649", "101.301.001838", "101.301.001802", "101.301.001738", "101.301.001412", "101.301.001765", "101.301.001814"],
    model: "MEAZON_BIZY_PLUG",
    vendor: "Meazon",
    description: "Bizy plug meter",

    exposes: [
        e::switch_(),
        e::power(),
        e::voltage(),
        e::current(),
        e::energy(),
    ],

    from_zigbee: [
        fz::command_on(),
        fz::command_off(),
        fz::on_off(),
        local::fz_meter(),
    ],
    to_zigbee: [tz::on_off()],

    extend: [
        local::se_metering_cluster(),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 10 }),
        zcl::bind("seMetering", #{ endpoint: 10 }),
        zcl::report("genOnOff", "onOff", 1, 65534, 0, #{ endpoint: 10 }),
        local::write_atr1(),
        local::report_line_frequency(),
    ],
});
