// Vimar 02973.B — Vimar IoT thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/vimar.ts, "02973.B").

device(#{
    zigbee_model: ["Thermostat_v0.1", "WheelThermostat_v1.0"],
    model: "02973.B",
    vendor: "Vimar",
    description: "Vimar IoT thermostat",

    exposes: [
        e::climate().with_setpoint("occupied_heating_setpoint", 4, 40, 0.1, access::ALL).with_setpoint("occupied_cooling_setpoint", 4, 40, 0.1, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["off", "heat", "cool"], access::ALL, "Mode of this device"),
    ],

    from_zigbee: [fz::thermostat()],
    to_zigbee: [tz::thermostat_local_temperature(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_occupied_cooling_setpoint(), tz::thermostat_system_mode()],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 10 }),
        zcl::bind("genIdentify", #{ endpoint: 10 }),
        zcl::bind("hvacThermostat", #{ endpoint: 10 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 10 }),
    ],
});
