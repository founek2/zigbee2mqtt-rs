// Meazon MEAZON_DINRAIL — DinRail 1-phase meter
// Port of the zigbee-herdsman-converters definition (src/devices/meazon.ts, "MEAZON_DINRAIL").

import "local";

device(#{
    zigbee_model: ["102.106.000235", "102.106.001111", "102.106.000348", "102.106.000256", "102.106.001242", "102.106.000540"],
    model: "MEAZON_DINRAIL",
    vendor: "Meazon",
    description: "DinRail 1-phase meter",

    exposes: [
        e::switch_(),
        e::power(),
        e::voltage(),
        e::current(),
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
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 10 }),
        local::write_atr1(),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 10 }),
        local::report_line_frequency(),
    ],
});
