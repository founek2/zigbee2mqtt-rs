// Develco SPLZB-134 — Power plug (type G)
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "SPLZB-134").

device(#{
    zigbee_model: ["SPLZB-134"],
    model: "SPLZB-134",
    vendor: "Develco",
    description: "Power plug (type G)",
    ota: true,
    endpoints: #{ "default": 2 },

    extend: [
        develco::gen_basic_cluster(),
        develco::read_gen_basic_primary_versions(),
        numeric(#{ name: "device_temperature", cluster: "genDeviceTempCfg", attribute: "currentTemperature", reporting: #{ min: "5_MINUTES", max: "1_HOUR", change: 2 }, description: "Temperature of the device", unit: "°C", access: "STATE_GET", entity_category: "diagnostic" }),
        electricity_meter(#{ ac_frequency: true, fz_metering: develco::fz_metering() }),
        on_off(),
    ],
});
