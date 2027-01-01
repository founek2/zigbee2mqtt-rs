// OpenLumi LR-DGNWG05LM — Lumi Router (for Xiaomi DGNWG05LM)
// Port of the zigbee-herdsman-converters definition (src/devices/openlumi.ts, "LR-DGNWG05LM").

device(#{
    zigbee_model: ["openlumi.gw_router.dgnwg05lm"],
    model: "LR-DGNWG05LM",
    vendor: "OpenLumi",
    description: "Lumi Router (for Xiaomi DGNWG05LM)",
    version: "0.0.1",

    extend: [
        numeric(#{ name: "device_temperature", cluster: "genDeviceTempCfg", attribute: "currentTemperature", reporting: #{ min: "5_MINUTES", max: "1_HOUR", change: 1 }, description: "Temperature of the device", unit: "°C", access: "STATE_GET", entity_category: "diagnostic" }),
    ],
});
