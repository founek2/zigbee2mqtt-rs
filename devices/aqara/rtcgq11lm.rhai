// Aqara RTCGQ11LM — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.sensor_motion.aq2").

device(#{
    zigbee_model: ["lumi.sensor_motion.aq2"],
    model: "RTCGQ11LM",
    vendor: "Aqara",
    description: "Motion sensor",

    exposes: [
        e::battery(),
        e::occupancy(),
        e::device_temperature(),
        e::battery_voltage(),
        e::illuminance(),
        e::power_outage_count(false),
    ],

    from_zigbee: [lumi::fz_basic(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }), fz::occupancy_with_timeout(), lumi::illuminance()],

    extend: [quirk_checkin_interval("1_HOUR")],
});
