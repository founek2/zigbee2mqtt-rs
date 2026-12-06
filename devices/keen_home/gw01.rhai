// Keen Home GW01 — Signal repeater
// Port of the zigbee-herdsman-converters definition (src/devices/keen_home.ts, "GW01").

device(#{
    zigbee_model: ["GW01-001-MP-1.0"],
    model: "GW01",
    vendor: "Keen Home",
    description: "Signal repeater",

    from_zigbee: [fz::linkquality_from_basic()],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::report("genBasic", "modelId", 3600, 14400, 1, #{ endpoint: 1 }),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
