// OpenLumi GWRJN5169 — Lumi Router (outdated firmware, update required)
// Port of the zigbee-herdsman-converters definition (src/devices/openlumi.ts, "GWRJN5169").

device(#{
    zigbee_model: ["openlumi.gw_router.jn5169"],
    model: "GWRJN5169",
    vendor: "OpenLumi",
    description: "Lumi Router (outdated firmware, update required)",

    extend: [
        numeric(#{ name: "device_temperature", cluster: "genDeviceTempCfg", attribute: "currentTemperature", reporting: false, description: "Temperature of the device", unit: "°C", access: "STATE_GET", entity_category: "diagnostic" }),
    ],
});
