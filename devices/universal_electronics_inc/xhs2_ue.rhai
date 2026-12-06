// Universal Electronics Inc XHS2-UE — Magnetic door & window contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/universal_electronics_inc.ts, "XHS2-UE").

device(#{
    zigbee_model: ["URC4460BC0-X-R"],
    model: "XHS2-UE",
    vendor: "Universal Electronics Inc",
    description: "Magnetic door & window contact sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
        e::temperature(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::temperature(), fz::battery(#{ voltage_to_percentage: "3V_2100" })],

    extend: [
        poll_control(#{ long_poll_interval: 24, checkin_interval: 13200 }),
    ],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
