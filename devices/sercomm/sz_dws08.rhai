// Sercomm SZ-DWS08 — Magnetic door & window contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sercomm.ts, "SZ-DWS08").

device(#{
    zigbee_model: ["SZ-DWS08N", "SZ-DWS08", "SZ-DWS08N-CZ3"],
    model: "SZ-DWS08",
    vendor: "Sercomm",
    description: "Magnetic door & window contact sensor",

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
    ],
});
