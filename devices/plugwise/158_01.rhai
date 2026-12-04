// Plugwise 158-01 — Lisa zone thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/plugwise.ts, "158-01").

device(#{
    zigbee_model: ["158-01"],
    model: "158-01",
    vendor: "Plugwise",
    description: "Lisa zone thermostat",

    extend: [
        thermostat(#{ setpoints: #{ values: #{ "occupiedHeatingSetpoint": #{ "min": 0, "max": 30, "step": 0.5 } } }, system_mode: #{ values: ["off", "auto"] } }),
        battery(),
    ],
});
