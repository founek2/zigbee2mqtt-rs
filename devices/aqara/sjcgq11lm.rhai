// Aqara SJCGQ11LM — Water leak sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.sensor_wleak.aq1").

device(#{
    zigbee_model: ["lumi.sensor_wleak.aq1"],
    model: "SJCGQ11LM",
    vendor: "Aqara",
    description: "Water leak sensor",

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::device_temperature(),
        e::power_outage_count(false),
        e::trigger_count(),
    ],

    from_zigbee: [lumi::fz_basic(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } })],

    extend: [
        quirk_checkin_interval("1_HOUR"),
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1", "battery_low"] }),
    ],
});
