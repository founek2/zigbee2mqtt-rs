// Nobø SPC-IZ — Control unit for panel heaters
// Port of the zigbee-herdsman-converters definition (src/devices/nobo.ts, "SPC-IZ").

device(#{
    zigbee_model: ["SPC-IZ"],
    model: "SPC-IZ",
    vendor: "Nobø",
    description: "Control unit for panel heaters",

    extend: [
        identify(),
        thermostat(#{ system_mode: #{ values: ["off", "heat"] }, running_mode: #{ values: ["off", "heat"] }, setpoints: #{ values: #{ "occupiedHeatingSetpoint": #{ "min": 7, "max": 32, "step": 1 }, "unoccupiedHeatingSetpoint": #{ "min": 7, "max": 32, "step": 1 } } }, local_temperature: #{ values: #{ "description": "Current temperature measured by the internal sensor" } } }),
    ],
});
