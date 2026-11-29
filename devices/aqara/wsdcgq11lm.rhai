// Aqara WSDCGQ11LM — Temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.weather").

device(#{
    zigbee_model: ["lumi.weather"],
    model: "WSDCGQ11LM",
    vendor: "Aqara",
    description: "Temperature and humidity sensor",

    exposes: [e::battery(), e::temperature(), e::humidity(), e::pressure(), e::battery_voltage()],

    from_zigbee: [lumi::fz_basic(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }), lumi::fz_temperature(), fz::humidity(), fz::pressure()],

    extend: [quirk_checkin_interval("1_HOUR"), force_power_source("Battery")],
});
