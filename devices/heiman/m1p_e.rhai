// Heiman M1P-E — Smart occupancy sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "M1P-E").

import "local";

device(#{
    zigbee_model: ["M1-PE", "M1P-E"],
    model: "M1P-E",
    vendor: "Heiman",
    description: "Smart occupancy sensor",
    ota: true,

    extend: [
        battery(),
        occupancy(#{ reporting_config: #{ min: 1, max: 0, change: 0 } }),
        custom_cluster("heimanClusterSpecial", 64656, #{ "sensorPreheatingState": #{ id: 0, type: 48 }, "sensorSelfCheckState": #{ id: 1, type: 48 }, "sensorFaultState": #{ id: 2, type: 33 }, "sensorPollutionLevel": #{ id: 3, type: 32 }, "sensorSensitivityLevel": #{ id: 4, type: 32 }, "sensorPrealarmThreshold": #{ id: 5, type: 48 }, "sensorLifeState": #{ id: 6, type: 48 }, "sensorLifeTime": #{ id: 7, type: 33 }, "deviceMuteControl": #{ id: 8, type: 32 }, "deviceMuteState": #{ id: 9, type: 25 }, "deviceCascadeControlEnable": #{ id: 10, type: 24 }, "deviceSoundToneType": #{ id: 11, type: 48 }, "deviceSoundControl": #{ id: 12, type: 72 }, "deviceBlinkControl": #{ id: 13, type: 72 }, "smokeAdValue": #{ id: 14, type: 33 }, "smokeAlarmType": #{ id: 15, type: 48 }, "smokeWaterMistState": #{ id: 16, type: 48 }, "smokeSensorData": #{ id: 17, type: 72 }, "deviceCascadeState": #{ id: 18, type: 48 }, "sensorPrealarmState": #{ id: 19, type: 48 }, "smokeConcentrationLevel": #{ id: 22, type: 32 }, "smokeChamberContaminationLevel": #{ id: 23, type: 32 }, "smokeConcentationUnit": #{ id: 24, type: 32 }, "emergencyStateControl": #{ id: 28, type: 32 }, "sensorSamplingPeriod": #{ id: 29, type: 33 }, "occupanySensorWorkMode": #{ id: 30, type: 24 }, "occupiedToOccupiedInterval": #{ id: 31, type: 33 }, "occupiedToOccupiedDuration": #{ id: 32, type: 33 }, "radarConfigParamOfSection1": #{ id: 33, type: 65 }, "radarConfigParamOfSection2": #{ id: 34, type: 65 }, "radarConfigParamOfSection3": #{ id: 35, type: 65 }, "radarConfigParamOfSection4": #{ id: 36, type: 65 }, "radarMicroThresholdParam": #{ id: 37, type: 65 }, "radarPersenceThresholdParam": #{ id: 38, type: 65 }, "radarLearningControl": #{ id: 39, type: 33 }, "radarLearningState": #{ id: 40, type: 48 }, "radarDetectionTargetRange": #{ id: 41, type: 33 }, "radarDetectionMinRange": #{ id: 43, type: 33 }, "radarDetectionMaxRange": #{ id: 44, type: 33 }, "shieldingSensorDetection": #{ id: 45, type: 33 }, "dewPoint": #{ id: 51, type: 41 }, "vpd": #{ id: 52, type: 33 }, "thi": #{ id: 53, type: 33 }, "heatIndex": #{ id: 54, type: 41 }, "soundVolume": #{ id: 71, type: 32 }, "indicatorLightControl": #{ id: 4096, type: 24 }, "indicatorLightNotDisturbStartTime": #{ id: 4097, type: 33 }, "indicatorLightNotDisturbEndTime": #{ id: 4098, type: 33 }, "indicatorLightNotDisturbEnable": #{ id: 4099, type: 32 }, "indicatorLightLevelControlOf1": #{ id: 4100, type: 32 }, "indicatorLightLevelControlOf2": #{ id: 4101, type: 32 }, "indicatorLightLevelControlOf3": #{ id: 4102, type: 32 }, "interconnectable": #{ id: 4103, type: 32 }, "indicatorLightOnOff": #{ id: 4104, type: 32 }, "remoteSelfTest": #{ id: 4105, type: 32 }, "fixedRoomName": #{ id: 4107, type: 48 }, "language": #{ id: 4108, type: 48 }, "floors": #{ id: 4110, type: 48 }, "fixedVoices": #{ id: 4111, type: 48 }, "temperatureOffset": #{ id: 4109, type: 41 }, "switchType": #{ id: 4112, type: 48 }, "humidityOffset": #{ id: 4114, type: 41 }, "rebootedCount": #{ id: 25, type: 33 }, "rejoinedCount": #{ id: 26, type: 33 }, "reportedPackages": #{ id: 27, type: 33 }, "illuminanceThreshold": #{ id: 42, type: 33 }, "mcuSoftwareVersion": #{ id: 48, type: 32 }, "wifiSsid": #{ id: 8192, type: 66 }, "wifiPassword": #{ id: 8193, type: 66 }, "wifiSsidCandidate": #{ id: 8194, type: 66 }, "wifiPasswordCandidate": #{ id: 8195, type: 66 }, "pictureQuantity": #{ id: 8196, type: 32 }, "pictureQuality": #{ id: 8197, type: 32 }, "serverAddress": #{ id: 8198, type: 66 }, "serverAddressCandidae": #{ id: 8199, type: 66 }, "serverPort": #{ id: 8200, type: 32 }, "authToken": #{ id: 8201, type: 66 }, "zoneCaptureMode": #{ id: 8202, type: 32 }, "sensorArmed": #{ id: 8203, type: 32 }, "wifiStatus": #{ id: 8204, type: 32 }, "wifiCandidateStatus": #{ id: 8205, type: 32 }, "wifiRssi": #{ id: 8206, type: 40 }, "serverStatus": #{ id: 8207, type: 40 }, "serverCandidateStatus": #{ id: 8208, type: 40 }, "cameraReady": #{ id: 8211, type: 40 }, "flashLightBrightness": #{ id: 8210, type: 40 }, "cameraMode": #{ id: 8212, type: 40 }, "lightEffect": #{ id: 8224, type: 48 }, "lightSpeed": #{ id: 8225, type: 32 }, "lightIntensity": #{ id: 8226, type: 32 }, "lightPalette": #{ id: 8227, type: 48 }, "lightCustom1": #{ id: 8228, type: 32 }, "lightCustom2": #{ id: 8229, type: 32 }, "lightCustom3": #{ id: 8230, type: 32 }, "lightOptions": #{ id: 8231, type: 24 }, "lightEffectCount": #{ id: 8232, type: 33 }, "lightPixelCount": #{ id: 8233, type: 33 } }, #{ manufacturer_code: 4619, commands: #{ "cameraActiveTrigger": #{ id: 1, parameters: [] }, "cameraTestTrigger": #{ id: 2, parameters: [] } } }),
        illuminance(#{ reporting: #{ min: 10, max: 1800, change: 16990 } }),
        temperature(#{ reporting: #{ min: 10, max: 3600, change: 200 } }),
        humidity(#{ reporting: #{ min: 10, max: 3600, change: 500 } }),
        numeric(#{ name: "target_distance", unit: "m", value_min: 1, value_max: 10, value_step: 0.01, scale: 100, cluster: "heimanClusterSpecial", attribute: "radarDetectionTargetRange", description: "The distance of target", access: "STATE_GET" }),
        local::device_fault_state(),
        identify(),
        numeric(#{ name: "unoccupied_delay", unit: "s", value_min: 5, value_max: 3600, cluster: "msOccupancySensing", attribute: "pirOToUDelay", description: "occupied to unoccupied delay", access: "ALL" }),
        numeric(#{ name: "radar_detection_min_range", unit: "m", value_min: 0, value_max: 6, value_step: 0.25, scale: 100, cluster: "heimanClusterSpecial", attribute: "radarDetectionMinRange", description: "The minimum detection range of the radar", access: "ALL" }),
        numeric(#{ name: "radar_detection_max_range", unit: "m", value_min: 0, value_max: 6, value_step: 0.25, scale: 100, cluster: "heimanClusterSpecial", attribute: "radarDetectionMaxRange", description: "The maximum detection range of the radar", access: "ALL" }),
        numeric(#{ name: "illuminance_threshold", unit: "lx", scale: 1, value_min: 0, value_max: 1000, cluster: "heimanClusterSpecial", attribute: "illuminanceThreshold", description: "when the illuminance exceeds the threshold, it activates local linkages.", access: "ALL" }),
        enum_lookup(#{ name: "sensitivity_level", lookup: [["low", 0], ["medium", 1], ["high", 2]], cluster: "heimanClusterSpecial", attribute: "sensorSensitivityLevel", description: "The sensitivity of Sensor", access: "ALL" }),
        enum_lookup(#{ name: "work_mode", lookup: [["pir", 1], ["radar", 2], ["pir_and_radar", 3]], cluster: "heimanClusterSpecial", attribute: "occupanySensorWorkMode", description: "occupany sensor work mode", access: "ALL" }),
        numeric(#{ name: "temperature_offset", unit: "", value_min: -15, value_max: 15, value_step: 0.1, scale: 100, cluster: "heimanClusterSpecial", attribute: "temperatureOffset", description: "used for temperature offset, unit: ℃", access: "ALL" }),
        numeric(#{ name: "humidity_offset", unit: "", value_min: -15, value_max: 15, value_step: 0.1, scale: 100, cluster: "heimanClusterSpecial", attribute: "humidityOffset", description: "used for humidity offset, unit: RH%", access: "ALL" }),
        binary(#{ name: "learning_control", value_on: ["start", 65534], value_off: ["reset", 65535], cluster: "heimanClusterSpecial", attribute: "radarLearningControl", description: "Radar learning mode, please wake up the device first.", access: "ALL" }),
        enum_lookup(#{ name: "learning_state", lookup: [["normal", 0], ["learning", 1], ["completed", 2], ["failed", 3]], cluster: "heimanClusterSpecial", attribute: "radarLearningState", description: "radar learning state", access: "STATE_GET" }),
        binary(#{ name: "work_indicator", value_on: ["On", 1], value_off: ["Off", 0], cluster: "heimanClusterSpecial", attribute: "indicatorLightLevelControlOf1", description: "Enable/disable the indicator on product", access: "ALL" }),
        numeric(#{ name: "reported_packages", unit: "", value_min: 0, value_max: 60000, cluster: "heimanClusterSpecial", attribute: "reportedPackages", description: "for diagnostic purpose, how many zigbee packages has the reported in a day.", access: "STATE_GET" }),
        numeric(#{ name: "rejoin_count", unit: "", value_min: 0, value_max: 60000, cluster: "heimanClusterSpecial", attribute: "rejoinedCount", description: "for diagnostic purpose, how many times has the product rejoined to zigbee network.", access: "STATE_GET" }),
        numeric(#{ name: "reboot_count", unit: "", value_min: 0, value_max: 60000, cluster: "heimanClusterSpecial", attribute: "rebootedCount", description: "for diagnostic purpose, how many times has the product rebooted.", access: "STATE_GET" }),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("msIlluminanceMeasurement", #{ endpoint: 1 }),
        zcl::bind("msOccupancySensing", #{ endpoint: 1 }),
        zcl::bind("heimanClusterSpecial", #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::read("msTemperatureMeasurement", ["measuredValue"], #{ endpoint: 1 }),
        zcl::read("msIlluminanceMeasurement", ["measuredValue"], #{ endpoint: 1 }),
        zcl::read("msOccupancySensing", ["occupancy", "pirOToUDelay"], #{ endpoint: 1 }),
        zcl::read("heimanClusterSpecial", ["sensorFaultState", "sensorSensitivityLevel", "occupanySensorWorkMode", "occupiedToOccupiedDuration", "radarLearningState", "radarDetectionTargetRange", "occupanyControlOnOffIlluminanceThreshold", "radarDetectionMinRange", "radarDetectionMaxRange", "humidityOffset", "temperatureOffset", "indicatorLightLevelControlOf1", "rebootedCount", "rejoinedCount", "reportedPackages"], #{ manufacturer_code: 4619, endpoint: 1 }),
        zcl::read("msRelativeHumidity", ["measuredValue"], #{ endpoint: 2 }),
    ],
});
