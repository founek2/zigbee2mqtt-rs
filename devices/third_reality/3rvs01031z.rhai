// Third Reality 3RVS01031Z — Zigbee vibration sensor
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RVS01031Z").

device(#{
    zigbee_model: ["3RVS01031Z"],
    model: "3RVS01031Z",
    vendor: "Third Reality",
    description: "Zigbee vibration sensor",
    ota: true,

    extend: [
        custom_cluster("3rVirationSpecialcluster", 65521, #{ "coolDownTime": #{ id: 4, type: 33, manufacturer_code: 4659 }, "xAxis": #{ id: 1, type: 41, manufacturer_code: 4659 }, "yAxis": #{ id: 2, type: 41, manufacturer_code: 4659 }, "zAxis": #{ id: 3, type: 41, manufacturer_code: 4659 }, "xAngle": #{ id: 5, type: 41, manufacturer_code: 4659 }, "yAngle": #{ id: 6, type: 41, manufacturer_code: 4659 }, "zAngle": #{ id: 7, type: 41, manufacturer_code: 4659 } }, #{ manufacturer_code: 4659 }),
        battery(),
        ias_zone_alarm(#{ zone_type: "vibration", zone_attributes: ["alarm_1"] }),
        numeric(#{ name: "cool_down_time", unit: "s", value_min: 0, value_max: 7200, cluster: "3rVirationSpecialcluster", attribute: "coolDownTime", description: "coolDownTime", access: "ALL" }),
        numeric(#{ name: "x_axis", cluster: "3rVirationSpecialcluster", attribute: "xAxis", description: "X axis acceleration", access: "STATE_GET" }),
        numeric(#{ name: "y_axis", cluster: "3rVirationSpecialcluster", attribute: "yAxis", description: "Y axis acceleration", access: "STATE_GET" }),
        numeric(#{ name: "z_axis", cluster: "3rVirationSpecialcluster", attribute: "zAxis", description: "Z axis acceleration", access: "STATE_GET" }),
    ],
});
