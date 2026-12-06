// Universal Electronics Inc XHS1-UE — Wireless digital pet resistant PIR detector
// Port of the zigbee-herdsman-converters definition (src/devices/universal_electronics_inc.ts, "XHS1-UE").

device(#{
    zigbee_model: ["URC4470BC0-X-R"],
    model: "XHS1-UE",
    vendor: "Universal Electronics Inc",
    description: "Wireless digital pet resistant PIR detector",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
        e::temperature(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1(), fz::temperature(), fz::battery(#{ voltage_to_percentage: "3V_2100" })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
