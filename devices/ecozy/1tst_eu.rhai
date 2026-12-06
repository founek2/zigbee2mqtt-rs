// eCozy 1TST-EU — Smart heating thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/ecozy.ts, "1TST-EU").

device(#{
    zigbee_model: ["Thermostat"],
    model: "1TST-EU",
    vendor: "eCozy",
    description: "Smart heating thermostat",

    exposes: [
        e::battery(),
        e::climate().with_setpoint("occupied_heating_setpoint", 7, 30, 1, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["off", "auto", "heat"], access::ALL, "Mode of this device").with_running_state(["idle", "heat"], access::STATE_GET, "The current running state").with_local_temperature_calibration(-2.5, 2.5, 0.1, access::ALL).with_pi_heating_demand(access::STATE_GET),
    ],

    from_zigbee: [fz::battery(), fz::thermostat()],
    to_zigbee: [tz::thermostat_local_temperature(), tz::thermostat_local_temperature_calibration(), tz::thermostat_occupancy(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_unoccupied_heating_setpoint(), tz::thermostat_setpoint_raise_lower(), tz::thermostat_remote_sensing(), tz::thermostat_control_sequence_of_operation(), tz::thermostat_system_mode(), tz::thermostat_weekly_schedule(), tz::thermostat_clear_weekly_schedule(), tz::thermostat_relay_status_log(), tz::thermostat_pi_heating_demand(), tz::thermostat_running_state()],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 3 }),
        zcl::bind("genPowerCfg", #{ endpoint: 3 }),
        zcl::bind("genIdentify", #{ endpoint: 3 }),
        zcl::bind("genTime", #{ endpoint: 3 }),
        zcl::bind("genPollCtrl", #{ endpoint: 3 }),
        zcl::bind("hvacThermostat", #{ endpoint: 3 }),
        zcl::bind("hvacUserInterfaceCfg", #{ endpoint: 3 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 3 }),
    ],
});
