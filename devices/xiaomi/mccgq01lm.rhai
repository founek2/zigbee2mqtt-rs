// Xiaomi MCCGQ01LM — Mi door and window sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.sensor_magnet"):
// fromZigbee lumi_basic + lumi_contact, meta.battery.voltageToPercentage {min: 2850, max: 3000}.

device(#{
    zigbee_model: ["lumi.sensor_magnet"],
    model: "MCCGQ01LM",
    vendor: "Xiaomi",
    description: "Mi door and window sensor",
    white_label: [
        #{ vendor: "Xiaomi", model: "YTC4039GL" },
        #{ vendor: "Xiaomi", model: "YTC4005CN" },
        #{ vendor: "Xiaomi", model: "YTC4015CN" },
        #{ vendor: "Xiaomi", model: "ZHTZ02LM" },
    ],

    exposes: [e::battery(), e::contact(), e::battery_voltage(), e::power_outage_count(false)],

    from_zigbee: [lumi::fz_basic(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }), lumi::fz_contact()],

    extend: [quirk_checkin_interval("1_HOUR")],
});
