// Topband TRV602WZ — Smart Thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/imou.ts, "TRV602WZ").

device(#{
    zigbee_model: ["TRV602WZ"],
    model: "TRV602WZ",
    vendor: "Topband",
    description: "Smart Thermostat",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2]], multi_endpoint_skip: ["state", "on", "off", "power_on_behavior", "local_temperature", "occupied_heating_setpoint", "occupied_cooling_setpoint", "system_mode", "running_state", "keypad_lockout", "temperature_display_mode", "programming_operation_mode"] }),
        battery(),
        identify(),
        on_off(),
        thermostat(#{ local_temperature: #{  }, running_state: #{ values: ["idle", "heat"] }, setpoints: #{ values: #{ "occupiedHeatingSetpoint": #{ "min": 7, "max": 30, "step": 0.5 } } }, system_mode: #{ values: ["off", "heat"] } }),
    ],
});
