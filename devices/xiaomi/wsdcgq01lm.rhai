// Xiaomi WSDCGQ01LM — Mi temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.sensor_ht").

device(#{
    zigbee_model: ["lumi.sens", "lumi.sensor_ht"],
    model: "WSDCGQ01LM",
    vendor: "Xiaomi",
    description: "Mi temperature and humidity sensor",
    white_label: [
        #{ vendor: "Xiaomi", model: "YTC4042GL" },
        #{ vendor: "Xiaomi", model: "YTC4007CN" },
        #{ vendor: "Xiaomi", model: "YTC4018CN" },
    ],

    exposes: [e::battery(), e::temperature(), e::humidity(), e::battery_voltage()],

    from_zigbee: [lumi::fz_basic(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }), lumi::fz_temperature(), fz::humidity()],

    extend: [quirk_checkin_interval("1_HOUR")],
});
