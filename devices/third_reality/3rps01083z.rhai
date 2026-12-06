// Third Reality 3RPS01083Z — Smart presence sensor R2
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RPS01083Z").

device(#{
    zigbee_model: ["3RPS01083Z"],
    model: "3RPS01083Z",
    vendor: "Third Reality",
    description: "Smart presence sensor R2",
    ota: true,

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1"] }),
        custom_cluster("3r24gRadarcluster", 65281, #{ "sensorSensitive": #{ id: 96, type: 32, manufacturer_code: 5127 }, "sensorCalibration": #{ id: 3, type: 32, manufacturer_code: 5127 } }, #{ manufacturer_code: 5127 }),
        enum_lookup(#{ name: "sensor_calibration", lookup: [["Press", 1]], cluster: "3r24gRadarcluster", attribute: "sensorCalibration", description: "sensor calibration", access: "ALL" }),
        numeric(#{ name: "sensor_sensitivity", value_min: 1, value_max: 5, cluster: "3r24gRadarcluster", attribute: "sensorSensitive", description: "sensor sensitive", access: "ALL" }),
    ],
});
