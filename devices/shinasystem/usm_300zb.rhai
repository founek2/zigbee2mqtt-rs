// ShinaSystem USM-300ZB — SiHAS multipurpose sensor
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "USM-300ZB").

device(#{
    zigbee_model: ["USM-300Z"],
    model: "USM-300ZB",
    vendor: "ShinaSystem",
    description: "SiHAS multipurpose sensor",
    ota: true,

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::temperature(),
        e::humidity(),
        e::occupancy(),
    ],

    from_zigbee: [fz::battery(#{ voltage_to_percentage: "3V_2100" }), fz::temperature(), fz::humidity(), fz::occupancy()],

    extend: [
        illuminance(#{ scale: "raw" }),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 1 }),
        zcl::bind("msOccupancySensing", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 30, 21600, 1, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::report("msOccupancySensing", "occupancy", 1, 600, 1, #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 20, 300, 10, #{ endpoint: 1 }),
        zcl::report("msRelativeHumidity", "measuredValue", 20, 300, 40, #{ endpoint: 1 }),
    ],
});
