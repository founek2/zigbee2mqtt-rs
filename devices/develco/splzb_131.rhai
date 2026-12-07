// Develco SPLZB-131 — Power plug
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "SPLZB-131").

device(#{
    zigbee_model: ["SPLZB-131"],
    model: "SPLZB-131",
    vendor: "Develco",
    description: "Power plug",
    ota: true,
    endpoints: #{ "default": 2 },
    to_zigbee: [tz::on_off()],

    extend: [
        develco::gen_basic_cluster(),
        develco::read_gen_basic_primary_versions(),
        numeric(#{ name: "device_temperature", cluster: "genDeviceTempCfg", attribute: "currentTemperature", reporting: #{ min: "5_MINUTES", max: "1_HOUR", change: 2 }, description: "Temperature of the device", unit: "°C", access: "STATE_GET", entity_category: "diagnostic" }),
        electricity_meter(#{ ac_frequency: true, fz_metering: develco::fz_metering() }),
        on_off(#{ power_on_behavior: false, configure_reporting: false }),
    ],

    configure: [
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 2 }),
    ],
});
