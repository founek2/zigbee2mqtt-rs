// Keen Home GW02 — Signal repeater
// Port of the zigbee-herdsman-converters definition (src/devices/keen_home.ts, "GW02").

device(#{
    zigbee_model: ["GW02-001-MP-1.0"],
    model: "GW02",
    vendor: "Keen Home",
    description: "Signal repeater",

    from_zigbee: [fz::linkquality_from_basic()],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::report("genBasic", "modelId", 3600, 14400, 1, #{ endpoint: 1 }),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
