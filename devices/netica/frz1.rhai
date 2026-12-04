// Netica FRZ1 — FreezBee, a smart thermostat designed to operate with Frisquet boilers
// Port of the zigbee-herdsman-converters definition (src/devices/netica.ts, "FRZ1").

device(#{
    zigbee_model: ["FRZ1"],
    model: "FRZ1",
    vendor: "Netica",
    description: "FreezBee, a smart thermostat designed to operate with Frisquet boilers",
    ota: true,

    extend: [
        temperature(),
        humidity(),
        thermostat(#{ local_temperature: #{ values: #{ "description": "Perceived room temperature. Can be measured on the device or defined using the remote temperature attribute." } }, setpoints: #{ values: #{ "occupiedHeatingSetpoint": #{ "min": 5, "max": 30, "step": 0.5 } } }, ctrl_seqe_of_oper: #{ values: ["heating_only"] }, running_state: #{ values: ["idle", "heat"] }, system_mode: #{ values: ["off", "heat"] } }),
        custom_cluster("hvacThermostat", 513, #{ "remoteTemperature": #{ id: 16384, type: 41, manufacturer_code: 65535 }, "useRemoteTemperature": #{ id: 16385, type: 16, manufacturer_code: 65535 }, "targetWaterTemperature": #{ id: 16386, type: 41, manufacturer_code: 65535 } }),
        numeric(#{ cluster: "hvacThermostat", attribute: "remoteTemperature", name: "remote_temperature", label: "Remote temperature", entity_category: "config", description: "The value of a remote temperature sensor. Note: synchronisation of this value with the remote temperature sensor needs to happen outside of Zigbee2MQTT.", value_min: 0, value_max: 99.9, value_step: 0.1, unit: "°C", scale: 100, precision: 1 }),
        binary(#{ cluster: "hvacThermostat", attribute: "useRemoteTemperature", name: "use_remote_temperature", entity_category: "config", description: "Whether to use the value of the internal temperature sensor or a remote temperature sensor for the perceived room temperature.", value_off: ["OFF", 0], value_on: ["ON", 1] }),
        numeric(#{ cluster: "hvacThermostat", attribute: "targetWaterTemperature", name: "target_water_temperature", label: "Target water temperature", access: "STATE_GET", entity_category: "diagnostic", description: "Target water temperature in the heating circuit.", value_min: 0, value_max: 99.9, value_step: 0.1, unit: "°C", scale: 100, precision: 1 }),
    ],
});
