// Third Reality 3RMS26Z — Smart PIR Sensor Gen2
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RMS26Z").

device(#{
    zigbee_model: ["3RMS26Z"],
    model: "3RMS26Z",
    vendor: "Third Reality",
    description: "Smart PIR Sensor Gen2",
    ota: true,

    extend: [
        force_power_source("Battery"),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "tamper"] }),
        battery(),
        illuminance(),
        custom_cluster("3rMotionV2SpecialCluster", 65281, #{ "sensitivity": #{ id: 0, type: 32, manufacturer_code: 5127 }, "coolDownTime": #{ id: 1, type: 33, manufacturer_code: 5127 }, "ledIndicator": #{ id: 2, type: 32, manufacturer_code: 5127 } }, #{ manufacturer_code: 5127 }),
        numeric(#{ name: "sensitivity", value_min: 1, value_max: 5, cluster: "3rMotionV2SpecialCluster", attribute: "sensitivity", description: "PIR sensor sensitivity level (1=lowest, 5=highest)", access: "ALL" }),
        numeric(#{ name: "cooldown", unit: "s", value_min: 0, value_max: 3600, cluster: "3rMotionV2SpecialCluster", attribute: "coolDownTime", description: "Cooldown time between motion detections (seconds)", access: "ALL" }),
        binary(#{ name: "led_indicator", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "3rMotionV2SpecialCluster", attribute: "ledIndicator", description: "LED indicator on motion detection", access: "ALL" }),
    ],
});
