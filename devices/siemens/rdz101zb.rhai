// Siemens RDZ101ZB — Connected Home wireless room thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/siemens.ts, "RDZ101ZB").

device(#{
    zigbee_model: ["RDZ101"],
    model: "RDZ101ZB",
    vendor: "Siemens",
    description: "Connected Home wireless room thermostat",

    extend: [
        battery(),
        thermostat(#{ setpoints: #{ values: #{ "occupiedHeatingSetpoint": #{ "min": 5, "max": 35, "step": 0.5 } } }, system_mode: #{ values: ["off", "heat"] }, running_state: #{ values: ["idle", "heat"] } }),
        bind_cluster(#{ cluster: "genPowerCfg", cluster_type: "input" }),
    ],
});
