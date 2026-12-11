// Heiman HS1MIS-3.0 — Smart occupancy sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS1MIS-3.0").

import "local";

device(#{
    zigbee_model: ["PIRILLSensor-EF-3.0"],
    model: "HS1MIS-3.0",
    vendor: "Heiman",
    description: "Smart occupancy sensor",
    from_zigbee: [fz::occupancy(), fz::battery()],
    exposes: [e::occupancy(), e::battery()],
    configure: [
        zcl::bind("msOccupancySensing", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("msOccupancySensing", "occupancy", 0, 3600, 0, #{ endpoint: 1 }),
    ],
    extend: [local::legacy_illuminance()],
});
