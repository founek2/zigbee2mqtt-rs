// Xiaomi RTCGQ01LM — Mi motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.sensor_motion").

device(#{
    zigbee_model: ["lumi.sensor_motion"],
    model: "RTCGQ01LM",
    vendor: "Xiaomi",
    description: "Mi motion sensor",
    white_label: [
        #{ vendor: "Xiaomi", model: "YTC4041GL" },
        #{ vendor: "Xiaomi", model: "YTC4004CN" },
        #{ vendor: "Xiaomi", model: "YTC4016CN" },
        #{ vendor: "Xiaomi", model: "ZHTZ02LM" },
    ],

    exposes: [e::battery(), e::occupancy(), e::battery_voltage(), e::power_outage_count(false)],

    from_zigbee: [lumi::fz_basic(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }), fz::occupancy_with_timeout()],

    extend: [quirk_checkin_interval("1_HOUR")],
});
