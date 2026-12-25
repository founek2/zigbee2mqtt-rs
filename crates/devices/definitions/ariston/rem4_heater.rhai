// Ariston Rem4 Heater — Boiler gateway (room thermostat interface)
// Port of the zigbee-herdsman-converters definition (src/devices/ariston.ts, "Rem4 Heater").

device(#{
    zigbee_model: ["Rem4 Heater"],
    model: "Rem4 Heater",
    vendor: "Ariston",
    description: "Boiler gateway (room thermostat interface)",

    extend: [
        on_off(#{ power_on_behavior: false }),
        // aristonExtend.ignoreRunningMode(): the thermostat converter never sees runningMode
        extend(#{ from_zigbee: [fz::remove_attributes("hvacThermostat", ["attributeReport", "readResponse"], ["runningMode"])] }),
        thermostat(#{ local_temperature: #{ values: #{ "description": "Room temperature measured by the boiler room unit" } }, setpoints: #{ values: #{ "occupiedHeatingSetpoint": #{ "min": 8.5, "max": 30, "step": 0.5 } } }, system_mode: #{ values: ["off", "heat"] }, ctrl_seqe_of_oper: #{ values: ["heating_only"], to_zigbee: #{ skip: true } } }),
        numeric(#{ name: "outdoor_temperature", cluster: "hvacThermostat", attribute: "outdoorTemp", description: "Outdoor temperature known by the boiler", unit: "°C", scale: 100, precision: 1, access: "STATE_GET", reporting: false }),
    ],
});
