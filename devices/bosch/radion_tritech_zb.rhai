// Bosch RADION TriTech ZB — Wireless motion detector
// Port of the zigbee-herdsman-converters definition (src/devices/bosch.ts, "RADION TriTech ZB").

device(#{
    zigbee_model: ["RFDL-ZB", "RFDL-ZB-EU", "RFDL-ZB-H", "RFDL-ZB-K", "RFDL-ZB-CHI", "RFDL-ZB-MS", "RFDL-ZB-ES", "RFPR-ZB", "RFPR-ZB-EU", "RFPR-ZB-CHI", "RFPR-ZB-ES", "RFPR-ZB-MS"],
    model: "RADION TriTech ZB",
    vendor: "Bosch",
    description: "Wireless motion detector",

    exposes: [
        e::temperature(),
        e::battery(),
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::temperature(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } }), fz::ias_occupancy_alarm_1()],

    extend: [
        illuminance(),
    ],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
