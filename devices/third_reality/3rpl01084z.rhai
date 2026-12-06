// Third Reality 3RPL01084Z — Multi-function smart presence sensor R3
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RPL01084Z").

device(#{
    zigbee_model: ["3RPL01084Z"],
    model: "3RPL01084Z",
    vendor: "Third Reality",
    description: "Multi-function smart presence sensor R3",
    ota: true,

    extend: [
        occupancy(),
        illuminance(),
        custom_cluster("3r60gRadarSpecialCluster", 1070, #{ "totalVolatileOrganicCompounds": #{ id: 0, type: 35, manufacturer_code: 5127 }, "presenceSensorDetectDistanceLevel": #{ id: 61442, type: 32, manufacturer_code: 5127 }, "tvocSensorCalibration": #{ id: 61441, type: 32, manufacturer_code: 5127 }, "tvocAlertThreshold": #{ id: 61443, type: 33, manufacturer_code: 5127 }, "motionDetectSensitivityLevel": #{ id: 61444, type: 32, manufacturer_code: 5127 }, "presenceDetectSensitivityLevel": #{ id: 61445, type: 32, manufacturer_code: 5127 }, "presenceHoldTimeLevel": #{ id: 61446, type: 32, manufacturer_code: 5127 }, "tvocAlertEnable": #{ id: 61447, type: 32, manufacturer_code: 5127 } }, #{ manufacturer_code: 5127 }),
        numeric(#{ name: "total_volatile_organic_compounds", cluster: "3r60gRadarSpecialCluster", attribute: "totalVolatileOrganicCompounds", unit: "ppb", description: "Measured TVOC value", access: "STATE_GET" }),
        enum_lookup(#{ name: "tvoc_sensor_calibration", lookup: [["Reset", 1]], cluster: "3r60gRadarSpecialCluster", attribute: "tvocSensorCalibration", description: "TVOC sensor calibration", access: "ALL" }),
        numeric(#{ name: "presence_sensor_sensitivity", value_min: 1, value_max: 6, cluster: "3r60gRadarSpecialCluster", attribute: "presenceSensorDetectDistanceLevel", description: "Presence sensor detect distance level", access: "ALL" }),
        numeric(#{ name: "tvoc_alert_threshold", value_min: 3000, value_max: 50000, cluster: "3r60gRadarSpecialCluster", attribute: "tvocAlertThreshold", unit: "ppb", description: "TVOC alert threshold", access: "ALL" }),
        binary(#{ name: "tvoc_alert_enable", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "3r60gRadarSpecialCluster", attribute: "tvocAlertEnable", description: "TVOC alert enable", access: "ALL" }),
        numeric(#{ name: "motion_detect_sensitivity_level", value_min: 0, value_max: 20, cluster: "3r60gRadarSpecialCluster", attribute: "motionDetectSensitivityLevel", unit: "level", description: "Set motion detect sensitivity level", access: "ALL" }),
        numeric(#{ name: "presence_detect_sensitivity_level", value_min: 0, value_max: 20, cluster: "3r60gRadarSpecialCluster", attribute: "presenceDetectSensitivityLevel", unit: "level", description: "Set Presence detect sensitivity level", access: "ALL" }),
        numeric(#{ name: "presence_hold_time_level", value_min: 1, value_max: 4, cluster: "3r60gRadarSpecialCluster", attribute: "presenceHoldTimeLevel", unit: "level", description: "Set Presence hold time level", access: "ALL" }),
        light(#{ color: #{ modes: ["xy"], enhanced_hue: true }, color_temp: #{ range: [154, 500] } }),
    ],
});
