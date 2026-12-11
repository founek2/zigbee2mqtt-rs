// Schneider Electric S520619 — Wiser Odace Smart thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "S520619").

import "local";

device(#{
    zigbee_model: ["S520619"],
    model: "S520619",
    vendor: "Schneider Electric",
    description: "Wiser Odace Smart thermostat",
    ota: true,

    exposes: [
        e::binary("keypad_lockout", access::STATE_SET, "lock1", "unlock").with_description("Enables/disables physical input on the device"),
        e::enum_("temperature_display_mode", access::ALL, ["celsius", "fahrenheit"]).with_description("The temperature format displayed on the thermostat screen"),
        e::climate().with_setpoint("occupied_heating_setpoint", 4, 30, 0.5, access::ALL).with_setpoint("occupied_cooling_setpoint", 4, 30, 0.5, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["off", "heat", "cool"], access::ALL, "Mode of this device").with_running_state(["idle", "heat", "cool"], access::STATE_GET, "The current running state").with_pi_heating_demand(access::STATE).with_pi_cooling_demand(access::STATE),
        e::temperature(),
        e::occupancy(),
    ],

    from_zigbee: [#{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| { let result = fz::thermostat().convert(msg, meta); if result != () && msg.data.pIHeatingDemand != () { result.running_state = if msg.data.pIHeatingDemand >= 10 { "heat" } else { "idle" }; } result } }, fz::metering(), local::fz_wiser_device_info(), fz::hvac_user_interface(), fz::temperature(), fz::occupancy()],
    to_zigbee: [tz::thermostat_occupied_heating_setpoint(), tz::thermostat_occupied_cooling_setpoint(), tz::thermostat_system_mode(), tz::thermostat_local_temperature(), tz::thermostat_control_sequence_of_operation(), local::tz_wiser_keypad_lockout(), tz::thermostat_temperature_display_mode(), tz::thermostat_running_state()],

    extend: [
        custom_cluster("wiserDeviceInfo", 65027, #{ "deviceInfo": #{ id: 32, type: 66 } }),
        custom_cluster("heatingCoolingOutputClusterServer", 65315, #{ "measuredTemperature": #{ id: 0, type: 41 }, "absMinHeatTemperatureLimit": #{ id: 3, type: 41 }, "absMaxHeatTemperatureLimit": #{ id: 4, type: 41 }, "absMinCoolTemperatureLimit": #{ id: 5, type: 41 }, "absMaxCoolTemperatureLimit": #{ id: 6, type: 41 }, "minHeatTemperatureLimit": #{ id: 21, type: 41 }, "maxHeatTemperatureLimit": #{ id: 22, type: 41 }, "minCoolTemperatureLimit": #{ id: 23, type: 41 }, "maxCoolTemperatureLimit": #{ id: 24, type: 41 }, "heatTemperatureHighLimit": #{ id: 32, type: 41 }, "heatTemperatureLowLimit": #{ id: 33, type: 41 }, "coolTemperatureHighLimit": #{ id: 34, type: 41 }, "coolTemperatureLowLimit": #{ id: 35, type: 41 }, "coolingOutputMode": #{ id: 48, type: 48 }, "heatingOutputMode": #{ id: 49, type: 48 }, "maximumIdleTime": #{ id: 65, type: 33 }, "antiIdleExerciseTime": #{ id: 66, type: 33 }, "preferredExerciseTime": #{ id: 67, type: 33 }, "minOffTime": #{ id: 68, type: 33 }, "minOnTime": #{ id: 69, type: 33 }, "maxOverallDutyCycle": #{ id: 57863, type: 33 }, "overallDutyCyclePeriod": #{ id: 57864, type: 33 }, "clusterRevision": #{ id: 65533, type: 33 } }, #{ manufacturer_code: 4190 }),
        enum_lookup(#{ name: "schneider_pilot_mode", cluster: "heatingCoolingOutputClusterServer", attribute: "heatingOutputMode", description: "Controls piloting mode (from 'old description'). According to SE the attribute is called 'Heating output mode', and the corresponding custom cluster is heatingCoolingOutputClusterServer.", entity_category: "config", access: "ALL", lookup: [["contactor", 1], ["pilot", 3]], manufacturer_code: 4190 }),
        extend(#{
            options: [e::numeric("measurement_poll_interval", access::SET).with_description("Polling interval of the occupied heating/cooling setpoint").with_value_min(-1)],
            poll: #{ interval: 20, option: "measurement_poll_interval", actions: [
                zcl::read("hvacThermostat", ["occupiedHeatingSetpoint", "occupiedCoolingSetpoint"], #{ endpoint: 1 }),
            ] },
        }),
    ],

    configure: [
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "pIHeatingDemand", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "pICoolingDemand", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedCoolingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 2 }),
        zcl::read("hvacUserInterfaceCfg", ["keypadLockout", "tempDisplayMode"], #{ endpoint: 1 }),
        zcl::bind("msOccupancySensing", #{ endpoint: 4 }),
        zcl::optional(zcl::report("hvacThermostat", "occupancy", 0, 3600, 0, #{ endpoint: 4 })),
    ],
});
