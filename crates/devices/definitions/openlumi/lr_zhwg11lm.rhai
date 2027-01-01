// OpenLumi LR-ZHWG11LM — Lumi Router (for Aqara ZHWG11LM)
// Port of the zigbee-herdsman-converters definition (src/devices/openlumi.ts, "LR-ZHWG11LM").

device(#{
    zigbee_model: ["openlumi.gw_router.zhwg11lm"],
    model: "LR-ZHWG11LM",
    vendor: "OpenLumi",
    description: "Lumi Router (for Aqara ZHWG11LM)",
    version: "0.0.1",

    extend: [
        numeric(#{ name: "device_temperature", cluster: "genDeviceTempCfg", attribute: "currentTemperature", reporting: #{ min: "5_MINUTES", max: "1_HOUR", change: 1 }, description: "Temperature of the device", unit: "°C", access: "STATE_GET", entity_category: "diagnostic" }),
    ],
});
