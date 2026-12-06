// Iris IL06_1 — Contact and temperature sensor
// Port of the zigbee-herdsman-converters definition (src/devices/iris.ts, "IL06_1").

device(#{
    zigbee_model: ["1116-S"],
    model: "IL06_1",
    vendor: "Iris",
    description: "Contact and temperature sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
        e::temperature(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::temperature(), fz::battery(#{ voltage_to_percentage: "3V_2100" })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::set_power_source("Battery"),
    ],
});
