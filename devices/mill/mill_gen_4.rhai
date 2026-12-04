// Mill Mill-gen-4 — WiFi heating panel gen4
// Port of the zigbee-herdsman-converters definition (src/devices/mill.ts, "Mill-gen-4").

device(#{
    zigbee_model: ["Panel gen4", "Mill Wi-Fi Panel Heater Gen4", "Mill Wi-Fi Panel Heater Gen4\u0000\u0000\u0000\u0018Mill Int"],
    model: "Mill-gen-4",
    vendor: "Mill",
    description: "WiFi heating panel gen4",

    extend: [
        identify(),
        thermostat(#{ setpoints: #{ values: #{ "occupiedHeatingSetpoint": #{ "min": 5, "max": 35, "step": 0.5 } } }, system_mode: #{ values: ["off", "heat"] } }),
    ],
});
