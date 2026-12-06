// Sikom 300-9715V10 — Thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/sikom.ts, "300-9715V10").

device(#{
    zigbee_model: ["300-9715 Z3 Thermostat EP"],
    model: "300-9715V10",
    vendor: "Sikom",
    description: "Thermostat",

    exposes: [
        e::climate().with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_setpoint("occupied_heating_setpoint", 5, 40, 0.5, access::ALL).with_system_mode(["off", "auto", "heat"], access::ALL, "Mode of this device"),
        e::binary("state", access::ALL, "ON", "OFF").with_description("Turn on or off."),
    ],

    from_zigbee: [fz::on_off(), fz::thermostat()],
    to_zigbee: [tz::on_off(), tz::thermostat_local_temperature(), tz::thermostat_system_mode(), tz::thermostat_occupied_heating_setpoint()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 1 }),
    ],
});
