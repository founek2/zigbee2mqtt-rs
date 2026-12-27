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
        reporting::battery_voltage(#{ endpoint: 1, min: 30, max: 21600, change: 1 }),
        reporting::occupancy(#{ endpoint: 1, min: 1, max: 600, change: 1 }),
        reporting::temperature(#{ endpoint: 1, min: 20, max: 300, change: 10 }),
        reporting::humidity(#{ endpoint: 1, min: 20, max: 300, change: 40 }),
    ],
});
