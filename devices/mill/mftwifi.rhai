// Mill MFTWIFI — Smart floor thermostat WiFi & Zigbee
// Port of the zigbee-herdsman-converters definition (src/devices/mill.ts, "MFTWIFI").

device(#{
    zigbee_model: ["Mill International\u0000Threa", "Mill InternationalThrea"],
    fingerprint: [
        #{ manufacturer_name: "Mill International\u0000Threa" },
        #{ manufacturer_name: "Mill InternationalThrea" },
    ],
    model: "MFTWIFI",
    vendor: "Mill",
    description: "Smart floor thermostat WiFi & Zigbee",

    extend: [
        thermostat(#{ setpoints: #{ values: #{ "occupiedHeatingSetpoint": #{ "min": 5, "max": 35, "step": 0.5 } } }, system_mode: #{ values: ["off", "heat"] } }),
    ],
});
