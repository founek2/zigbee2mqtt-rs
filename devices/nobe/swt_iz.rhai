// Nobø SWT-IZ — Smart thermostat for floor heating control
// Port of the zigbee-herdsman-converters definition (src/devices/nobo.ts, "SWT-IZ").

device(#{
    zigbee_model: ["SWT-IZ"],
    model: "SWT-IZ",
    vendor: "Nobø",
    description: "Smart thermostat for floor heating control",

    extend: [
        identify(),
        thermostat(#{ system_mode: #{ values: ["off", "heat"] }, running_mode: #{ values: ["off", "heat"] }, setpoints: #{ values: #{ "occupiedHeatingSetpoint": #{ "min": 7, "max": 32, "step": 1 }, "unoccupiedHeatingSetpoint": #{ "min": 7, "max": 32, "step": 1 } } }, local_temperature: #{ values: #{ "description": "Current temperature measured by the internal sensor" } } }),
    ],
});
