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
        custom_cluster("wiserDeviceInfo", 65027, #{ "deviceInfo": #{ id: 32, type: 66, write: true } }),
        custom_cluster("heatingCoolingOutputClusterServer", 65315, #{ "measuredTemperature": #{ id: 0, type: 41, max: 32767 }, "absMinHeatTemperatureLimit": #{ id: 3, type: 41, max: 32767 }, "absMaxHeatTemperatureLimit": #{ id: 4, type: 41, max: 32767 }, "absMinCoolTemperatureLimit": #{ id: 5, type: 41, max: 32767 }, "absMaxCoolTemperatureLimit": #{ id: 6, type: 41, max: 32767 }, "minHeatTemperatureLimit": #{ id: 21, type: 41, write: true, max: 32767 }, "maxHeatTemperatureLimit": #{ id: 22, type: 41, write: true, max: 32767 }, "minCoolTemperatureLimit": #{ id: 23, type: 41, write: true, max: 32767 }, "maxCoolTemperatureLimit": #{ id: 24, type: 41, write: true, max: 32767 }, "heatTemperatureHighLimit": #{ id: 32, type: 41, write: true, max: 32767 }, "heatTemperatureLowLimit": #{ id: 33, type: 41, write: true, max: 32767 }, "coolTemperatureHighLimit": #{ id: 34, type: 41, write: true, max: 32767 }, "coolTemperatureLowLimit": #{ id: 35, type: 41, write: true, max: 32767 }, "coolingOutputMode": #{ id: 48, type: 48, write: true }, "heatingOutputMode": #{ id: 49, type: 48, write: true }, "maximumIdleTime": #{ id: 65, type: 33, write: true, max: 8784 }, "antiIdleExerciseTime": #{ id: 66, type: 33, write: true, max: 3600 }, "preferredExerciseTime": #{ id: 67, type: 33, write: true, max: 1439 }, "minOffTime": #{ id: 68, type: 33, write: true }, "minOnTime": #{ id: 69, type: 33, write: true }, "maxOverallDutyCycle": #{ id: 57863, type: 33, write: true, min: 900, max: 3600 }, "overallDutyCyclePeriod": #{ id: 57864, type: 33, write: true, max: 1440 }, "clusterRevision": #{ id: 65533, type: 33, max: 65534 } }, #{ manufacturer_code: 4190 }),
        enum_lookup(#{ name: "schneider_pilot_mode", cluster: "heatingCoolingOutputClusterServer", attribute: "heatingOutputMode", description: "Heating output mode", entity_category: "config", access: "ALL", lookup: [["disabled", 0], ["contactor", 1], ["pilot", 3]], manufacturer_code: 4190 }),
        custom_cluster("hvacUserInterfaceCfg", 516, #{ "displayBrightnessActive": #{ id: 57344, type: 32, manufacturer_code: 4190, write: true, min: 0, max: 100 }, "displayBrightnessInactive": #{ id: 57345, type: 32, manufacturer_code: 4190, write: true, min: 0, max: 100 }, "displayActiveTimeout": #{ id: 57346, type: 33, manufacturer_code: 4190, write: true, min: 5, max: 600 } }),
        numeric(#{ name: "display_brightness_active", cluster: "hvacUserInterfaceCfg", attribute: "displayBrightnessActive", description: "Sets brightness of the temperature display during active state", entity_category: "config", unit: "%", value_min: 0, value_max: 100, value_step: 1, manufacturer_code: 4190 }),
        numeric(#{ name: "display_brightness_inactive", cluster: "hvacUserInterfaceCfg", attribute: "displayBrightnessInactive", description: "Sets brightness of the temperature display during inactive state", entity_category: "config", unit: "%", value_min: 0, value_max: 100, value_step: 1, manufacturer_code: 4190 }),
        numeric(#{ name: "display_active_timeout", cluster: "hvacUserInterfaceCfg", attribute: "displayActiveTimeout", description: "Sets timeout of the temperature display active state", entity_category: "config", unit: "seconds", value_min: 5, value_max: 600, value_step: 5, manufacturer_code: 4190 }),
        extend(#{
            options: [e::numeric("measurement_poll_interval", access::SET).with_description("Polling interval of the occupied heating/cooling setpoint").with_value_min(-1)],
            poll: #{ interval: 20, option: "measurement_poll_interval", actions: [
                zcl::read("hvacThermostat", ["occupiedHeatingSetpoint", "occupiedCoolingSetpoint"], #{ endpoint: 1 }),
            ] },
        }),
    ],

    configure: [
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        reporting::thermostat_pi_heating_demand(#{ endpoint: 1 }),
        reporting::thermostat_pi_cooling_demand(#{ endpoint: 1 }),
        reporting::thermostat_occupied_heating_setpoint(#{ endpoint: 1 }),
        reporting::thermostat_occupied_cooling_setpoint(#{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 2 }),
        zcl::read("hvacUserInterfaceCfg", ["keypadLockout", "tempDisplayMode"], #{ endpoint: 1 }),
        zcl::bind("msOccupancySensing", #{ endpoint: 4 }),
        zcl::optional(reporting::thermostat_occupancy(#{ endpoint: 4 })),
    ],
});
