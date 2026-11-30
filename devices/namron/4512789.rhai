// Namron 4512789 — Zigbee smart plug 16A IP44
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512789").

device(#{
    zigbee_model: ["4512789"],
    model: "4512789",
    vendor: "Namron",
    description: "Zigbee smart plug 16A IP44",

    extend: [
        numeric(#{ name: "device_temperature", cluster: "genDeviceTempCfg", attribute: "currentTemperature", reporting: false, description: "Temperature of the device", unit: "°C", access: "STATE_GET", entity_category: "diagnostic", scale: 100 }),
        on_off(),
        electricity_meter(),
    ],
});
