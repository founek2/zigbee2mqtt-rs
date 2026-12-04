// Acova IHC-Enki — Acova Madras IHC towel radiator (Zigbee thermostat)
// Port of the zigbee-herdsman-converters definition (src/devices/acova.ts, "IHC-Enki").

device(#{
    zigbee_model: ["IHC-Enki"],
    model: "IHC-Enki",
    vendor: "Acova",
    description: "Acova Madras IHC towel radiator (Zigbee thermostat)",

    extend: [
        thermostat(#{ setpoints: #{ values: #{ "occupiedHeatingSetpoint": #{ "min": 7, "max": 30, "step": 0.5 } } }, local_temperature_calibration: #{ values: #{ "min": -5, "max": 5, "step": 0.1 } }, system_mode: #{ values: ["off", "heat", "auto"] } }),
    ],
});
