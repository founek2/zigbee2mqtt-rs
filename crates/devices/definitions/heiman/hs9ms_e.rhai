// Heiman HS9MS-E — Smart motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS9MS-E").

import "local";

const HEIMAN = 4619;

// `validateCameraText(value, maxLength)`: a string of at most `max` UTF-8 bytes
fn camera_text(value, max) {
    if type_of(value) != "string" || buffer::from_utf8(value).len() > max {
        throw `Value must be a string of at most ${max} bytes`;
    }
}

fn osd_text(value) {
    if type_of(value) != "string" || !regex_test(`^[\x20-\x7e\n]*$`, value) {
        throw "OSD text must contain only printable ASCII and newlines";
    }
}

fn rtsp_text(value, what) {
    if value.len() == 0 || value.contains("\x00") {
        throw `${what} must be nonempty and contain no null characters`;
    }
}

device(#{
    zigbee_model: ["HS9MS-E"],
    model: "HS9MS-E",
    vendor: "Heiman",
    description: "Smart motion sensor",

    from_zigbee: [
        local::fz_heiman_cluster_special(),
        // fzLocal.heiman_camera_status
        #{ cluster: "heimanClusterSpecial", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let v = msg.data.cameraStatus;
                if v == () { () } else { #{ camera_status: v.to_hex() } }
            } },
    ],
    to_zigbee: [#{ key: ["camera_status"], convert_get: |key, meta| [zcl::read("heimanClusterSpecial", ["cameraStatus"])] }],
    exposes: [e::text("camera_status", access::STATE_GET).with_description("Raw 9-byte camera status in hexadecimal").with_category("diagnostic")],

    configure: [
        zcl::read("ssIasZone", ["zoneStatus", "zoneState", "iasCieAddr", "zoneId"]),
        zcl::read("msTemperatureMeasurement", ["measuredValue"]),
        zcl::read("msIlluminanceMeasurement", ["measuredValue"]),
        zcl::read("heimanClusterSpecial", ["sensorSensitivityLevel", "illuminanceThreshold", "mcuSoftwareVersion", "sensorArmed"], #{ manufacturer_code: HEIMAN }),
        zcl::read("heimanClusterSpecial", ["pictureQuantity", "pictureQuality", "zoneCaptureMode", "serverPort"], #{ manufacturer_code: HEIMAN }),
        zcl::read("heimanClusterSpecial", ["wifiStatus", "wifiCandidateStatus", "wifiRssi", "serverStatus"], #{ manufacturer_code: HEIMAN }),
        zcl::read("heimanClusterSpecial", ["serverCandidateStatus", "cameraReady", "wifiProvisioningStatus", "flashLightBrightness"], #{ manufacturer_code: HEIMAN }),
        zcl::read("heimanClusterSpecial", ["cameraGop", "cameraAudioEnable", "cameraDayNightMode", "cameraMode"], #{ manufacturer_code: HEIMAN }),
        zcl::read("heimanClusterSpecial", ["cameraImageSize", "cameraVideoDuration"], #{ manufacturer_code: HEIMAN }),
        zcl::read("heimanClusterSpecial", ["cameraSubtype", "cameraCaptureMethod", "cameraCaptureInterval", "cameraInitQp"], #{ manufacturer_code: HEIMAN }),
        zcl::read("heimanClusterSpecial", ["cameraFlip", "cameraMirror", "cameraOsdEnable", "cameraVideoCodec"], #{ manufacturer_code: HEIMAN }),
        zcl::read("heimanClusterSpecial", ["cameraFrameRate", "cameraBitRate"], #{ manufacturer_code: HEIMAN }),
        zcl::read("heimanClusterSpecial", ["cameraStatus"], #{ manufacturer_code: HEIMAN }),
        zcl::read("heimanClusterSpecial", ["wifiSsid"], #{ manufacturer_code: HEIMAN }),
        zcl::read("heimanClusterSpecial", ["wifiSsidCandidate"], #{ manufacturer_code: HEIMAN }),
        zcl::read("heimanClusterSpecial", ["cameraRtspUser"], #{ manufacturer_code: HEIMAN }),
        zcl::read("heimanClusterSpecial", ["cameraOsdText"], #{ manufacturer_code: HEIMAN }),
    ],

    extend: [
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
        local::legacy_illuminance(),
        battery(),
        custom_cluster("heimanClusterSpecial", 64656, #{ "sensorPreheatingState": #{ id: 0, type: 48, write: true }, "sensorSelfCheckState": #{ id: 1, type: 48, write: true }, "sensorFaultState": #{ id: 2, type: 33, write: true }, "sensorPollutionLevel": #{ id: 3, type: 32, write: true }, "sensorSensitivityLevel": #{ id: 4, type: 32, write: true }, "sensorPrealarmThreshold": #{ id: 5, type: 48, write: true }, "sensorLifeState": #{ id: 6, type: 48, write: true }, "sensorLifeTime": #{ id: 7, type: 33, write: true }, "deviceMuteControl": #{ id: 8, type: 32, write: true }, "deviceMuteState": #{ id: 9, type: 25, write: true }, "deviceCascadeControlEnable": #{ id: 10, type: 24, write: true }, "deviceSoundToneType": #{ id: 11, type: 48, write: true }, "deviceSoundControl": #{ id: 12, type: 72, write: true }, "deviceBlinkControl": #{ id: 13, type: 72, write: true }, "smokeAdValue": #{ id: 14, type: 33, write: true }, "smokeAlarmType": #{ id: 15, type: 48, write: true }, "smokeWaterMistState": #{ id: 16, type: 48, write: true }, "smokeSensorData": #{ id: 17, type: 72, write: true }, "deviceCascadeState": #{ id: 18, type: 48, write: true }, "sensorPrealarmState": #{ id: 19, type: 48, write: true }, "smokeConcentrationLevel": #{ id: 22, type: 32 }, "smokeChamberContaminationLevel": #{ id: 23, type: 32 }, "smokeConcentationUnit": #{ id: 24, type: 32 }, "emergencyStateControl": #{ id: 28, type: 32, write: true }, "sensorSamplingPeriod": #{ id: 29, type: 33, write: true }, "occupanySensorWorkMode": #{ id: 30, type: 24, write: true }, "occupiedToOccupiedInterval": #{ id: 31, type: 33, write: true }, "occupiedToOccupiedDuration": #{ id: 32, type: 33, write: true }, "radarConfigParamOfSection1": #{ id: 33, type: 65, write: true }, "radarConfigParamOfSection2": #{ id: 34, type: 65, write: true }, "radarConfigParamOfSection3": #{ id: 35, type: 65, write: true }, "radarConfigParamOfSection4": #{ id: 36, type: 65, write: true }, "radarMicroThresholdParam": #{ id: 37, type: 65, write: true }, "radarPersenceThresholdParam": #{ id: 38, type: 65, write: true }, "radarLearningControl": #{ id: 39, type: 33, write: true }, "radarLearningState": #{ id: 40, type: 48 }, "radarDetectionTargetRange": #{ id: 41, type: 33 }, "radarDetectionMinRange": #{ id: 43, type: 33, write: true }, "radarDetectionMaxRange": #{ id: 44, type: 33, write: true }, "shieldingSensorDetection": #{ id: 45, type: 33, write: true }, "dewPoint": #{ id: 51, type: 41 }, "vpd": #{ id: 52, type: 33 }, "thi": #{ id: 53, type: 33 }, "heatIndex": #{ id: 54, type: 41 }, "soundVolume": #{ id: 71, type: 32, write: true }, "radarMicroCurrentSnr": #{ id: 74, type: 65 }, "radarPersenceCurrentSnr": #{ id: 75, type: 65 }, "indicatorLightControl": #{ id: 4096, type: 24, write: true }, "indicatorLightNotDisturbStartTime": #{ id: 4097, type: 33, write: true }, "indicatorLightNotDisturbEndTime": #{ id: 4098, type: 33, write: true }, "indicatorLightNotDisturbEnable": #{ id: 4099, type: 32, write: true }, "indicatorLightLevelControlOf1": #{ id: 4100, type: 32, write: true }, "indicatorLightLevelControlOf2": #{ id: 4101, type: 32, write: true }, "indicatorLightLevelControlOf3": #{ id: 4102, type: 32, write: true }, "interconnectable": #{ id: 4103, type: 32 }, "indicatorLightOnOff": #{ id: 4104, type: 32, write: true }, "remoteSelfTest": #{ id: 4105, type: 32 }, "fixedRoomName": #{ id: 4107, type: 48, write: true }, "language": #{ id: 4108, type: 48, write: true }, "floors": #{ id: 4110, type: 48, write: true }, "fixedVoices": #{ id: 4111, type: 48, write: true }, "temperatureOffset": #{ id: 4109, type: 41, write: true }, "switchType": #{ id: 4112, type: 48, write: true }, "humidityOffset": #{ id: 4114, type: 41, write: true }, "rebootedCount": #{ id: 25, type: 33 }, "rejoinedCount": #{ id: 26, type: 33 }, "reportedPackages": #{ id: 27, type: 33 }, "illuminanceThreshold": #{ id: 42, type: 33, write: true }, "mcuSoftwareVersion": #{ id: 48, type: 32 }, "cameraImageSize": #{ id: 8184, type: 32, write: true }, "cameraVideoDuration": #{ id: 8185, type: 33, write: true }, "cameraGop": #{ id: 8186, type: 33, write: true }, "cameraAudioEnable": #{ id: 8187, type: 32, write: true }, "cameraRtspUser": #{ id: 8188, type: 66, write: true }, "cameraRtspPassword": #{ id: 8189, type: 66, write: true }, "cameraDayNightMode": #{ id: 8190, type: 32, write: true }, "cameraStatus": #{ id: 8191, type: 65 }, "wifiSsid": #{ id: 8192, type: 66, write: true }, "wifiPassword": #{ id: 8193, type: 66, write: true }, "wifiSsidCandidate": #{ id: 8194, type: 66, write: true }, "wifiPasswordCandidate": #{ id: 8195, type: 66, write: true }, "pictureQuantity": #{ id: 8196, type: 32, write: true }, "pictureQuality": #{ id: 8197, type: 32, write: true }, "serverAddress": #{ id: 8198, type: 66, write: true }, "serverAddressCandidate": #{ id: 8199, type: 66, write: true }, "serverPort": #{ id: 8200, type: 33, write: true }, "authToken": #{ id: 8201, type: 66, write: true }, "zoneCaptureMode": #{ id: 8202, type: 32, write: true }, "sensorArmed": #{ id: 8203, type: 32, write: true }, "wifiStatus": #{ id: 8204, type: 32 }, "wifiCandidateStatus": #{ id: 8205, type: 32 }, "wifiRssi": #{ id: 8206, type: 32, write: true }, "serverStatus": #{ id: 8207, type: 32 }, "serverCandidateStatus": #{ id: 8208, type: 32 }, "cameraReady": #{ id: 8209, type: 32 }, "wifiProvisioningStatus": #{ id: 8210, type: 32, write: true }, "flashLightBrightness": #{ id: 8211, type: 32, write: true }, "cameraMode": #{ id: 8212, type: 32, write: true }, "cameraSubtype": #{ id: 8213, type: 32, write: true }, "cameraCaptureMethod": #{ id: 8214, type: 32, write: true }, "cameraCaptureInterval": #{ id: 8215, type: 35, write: true }, "cameraInitQp": #{ id: 8216, type: 33, write: true }, "cameraFlip": #{ id: 8217, type: 32, write: true }, "cameraMirror": #{ id: 8218, type: 32, write: true }, "cameraOsdEnable": #{ id: 8219, type: 32, write: true }, "cameraOsdText": #{ id: 8220, type: 66, write: true }, "cameraVideoCodec": #{ id: 8221, type: 32, write: true }, "cameraFrameRate": #{ id: 8222, type: 32, write: true }, "cameraBitRate": #{ id: 8223, type: 35, write: true }, "lightEffect": #{ id: 8224, type: 48, write: true }, "lightSpeed": #{ id: 8225, type: 32, write: true }, "lightIntensity": #{ id: 8226, type: 32, write: true }, "lightPalette": #{ id: 8227, type: 48, write: true }, "lightCustom1": #{ id: 8228, type: 32, write: true }, "lightCustom2": #{ id: 8229, type: 32, write: true }, "lightCustom3": #{ id: 8230, type: 32, write: true }, "lightOptions": #{ id: 8231, type: 24, write: true }, "lightEffectCount": #{ id: 8232, type: 33 }, "lightPixelCount": #{ id: 8233, type: 33, write: true } }, #{ manufacturer_code: 4619, commands: #{ "cameraActiveTrigger": #{ id: 1, parameters: [] }, "cameraTestTrigger": #{ id: 2, parameters: [] } } }),
        // HS9MS-E rejects the shared UINT8 type for this attribute.
        enum_lookup(#{ name: "pir_sensitivity_level", lookup: [["disabled", 0], ["low", 1], ["medium", 2], ["high", 3]], cluster: "heimanClusterSpecial", attribute: #{ id: 0x0004, type: 0x30 }, description: "The sensitivity of PIR Sensor", access: "ALL" }),
        binary(#{ name: "sensor_armed", value_on: ["Armed", 1], value_off: ["Disarmed", 0], cluster: "heimanClusterSpecial", attribute: "sensorArmed", description: "armed", access: "ALL" }),
        numeric(#{ name: "illuminance_threshold", unit: "Lx", scale: 1, value_min: 0, value_max: 1000, cluster: "heimanClusterSpecial", attribute: "illuminanceThreshold", description: "when the illuminance exceeds the threshold, it activates local linkages.", access: "ALL" }),
        local::sensor_active_trigger(),
        local::sensor_test_trigger(),
        enum_lookup(#{ name: "camera_ready", lookup: [["unavailable", 0], ["low_power", 1], ["normal", 2], ["advanced", 3]], cluster: "heimanClusterSpecial", attribute: "cameraReady", description: "Camera readiness status", access: "STATE_GET" }),
        enum_lookup(#{ name: "camera_mode", lookup: [["capture", 0], ["video", 1], ["ota", 2]], cluster: "heimanClusterSpecial", attribute: "cameraMode", description: "Camera operating mode", access: "ALL", entity_category: "config" }),
        numeric(#{ name: "camera_image_size", cluster: "heimanClusterSpecial", attribute: "cameraImageSize", description: "Image size: 0 640x360, 1 640x480, 2 1280x720, 3 960x1080, 4 1920x1080; takes effect on next start", access: "ALL", entity_category: "config", value_min: 0, value_max: 4, value_step: 1, scale: #{ from: |v, meta| v, to: |v, meta| { if !is_integer(v) || v < 0 || v > 4 { throw "Image size must be an integer from 0 to 4"; } v } } }),
        numeric(#{ name: "camera_video_duration", cluster: "heimanClusterSpecial", attribute: "cameraVideoDuration", description: "Video runtime; takes effect on next start", access: "ALL", entity_category: "config", value_min: 1, value_max: 600, value_step: 1, unit: "s", scale: #{ from: |v, meta| v, to: |v, meta| { if !is_integer(v) || v < 1 || v > 600 { throw "Video duration must be an integer from 1 to 600"; } v } } }),
        numeric(#{ name: "camera_subtype", cluster: "heimanClusterSpecial", attribute: "cameraSubtype", description: "Subtype: capture 0 JPEG / 1 H.265; video 0 RTSP / 1 HTTP JPEG; OTA 0 APP / 1 firmware", access: "ALL", entity_category: "config", value_min: 0, value_max: 1, value_step: 1 }),
        enum_lookup(#{ name: "camera_capture_method", lookup: [["aov", 0], ["normal", 1]], cluster: "heimanClusterSpecial", attribute: "cameraCaptureMethod", description: "Capture method (capture mode only)", access: "ALL", entity_category: "config" }),
        numeric(#{ name: "camera_capture_interval", cluster: "heimanClusterSpecial", attribute: "cameraCaptureInterval", description: "Capture interval; AOV requires at least 1 second, 0 means no additional wait in Normal or HTTP JPEG mode", access: "ALL", entity_category: "config", value_min: 0, value_max: 2147483, value_step: 1, unit: "s" }),
        numeric(#{ name: "picture_quantity", unit: "", scale: 1, value_min: 1, value_max: 20, cluster: "heimanClusterSpecial", attribute: "pictureQuantity", description: "picture quantity", access: "ALL" }),
        numeric(#{ name: "picture_quality", unit: "", scale: 1, value_min: 0, value_max: 100, cluster: "heimanClusterSpecial", attribute: "pictureQuality", description: "picture quality", access: "ALL" }),
        numeric(#{ name: "zone_capture_mode", cluster: "heimanClusterSpecial", attribute: "zoneCaptureMode", description: "Zone capture mode", access: "ALL", entity_category: "config", value_min: 0, value_max: 255 }),
        numeric(#{ name: "camera_init_qp", cluster: "heimanClusterSpecial", attribute: "cameraInitQp", description: "Initial QP (capture mode only)", access: "ALL", entity_category: "config", value_min: 0, value_max: 100, value_step: 1 }),
        enum_lookup(#{ name: "camera_day_night_mode", lookup: [["day_color", 0], ["day_black_and_white", 1], ["night_color", 2], ["night_black_and_white", 3]], cluster: "heimanClusterSpecial", attribute: "cameraDayNightMode", description: "Camera day/night mode", access: "ALL", entity_category: "config" }),
        binary(#{ name: "camera_flip", value_on: [true, 1], value_off: [false, 0], cluster: "heimanClusterSpecial", attribute: "cameraFlip", description: "Flip camera image vertically", access: "ALL", entity_category: "config" }),
        binary(#{ name: "camera_mirror", value_on: [true, 1], value_off: [false, 0], cluster: "heimanClusterSpecial", attribute: "cameraMirror", description: "Mirror camera image horizontally", access: "ALL", entity_category: "config" }),
        numeric(#{ name: "flash_light_brightness", cluster: "heimanClusterSpecial", attribute: "flashLightBrightness", description: "Camera flash brightness", access: "ALL", entity_category: "config", value_min: 0, value_max: 255 }),
        binary(#{ name: "camera_osd_enable", value_on: [true, 1], value_off: [false, 0], cluster: "heimanClusterSpecial", attribute: "cameraOsdEnable", description: "Enable camera on-screen display", access: "ALL", entity_category: "config" }),
        text(#{ name: "camera_osd_text", cluster: "heimanClusterSpecial", attribute: "cameraOsdText", description: "OSD text: printable ASCII and newlines, up to 64 bytes; empty when OSD is disabled", access: "ALL", entity_category: "config", validate: |value, meta| { camera_text(value, 64); osd_text(value); } }),
        enum_lookup(#{ name: "camera_video_codec", lookup: [["h264", 0], ["h265", 1]], cluster: "heimanClusterSpecial", attribute: "cameraVideoCodec", description: "Video codec (RTSP only)", access: "ALL", entity_category: "config" }),
        numeric(#{ name: "camera_frame_rate", cluster: "heimanClusterSpecial", attribute: "cameraFrameRate", description: "Video frame rate (RTSP only; reference value 15)", access: "ALL", entity_category: "config", value_min: 1, value_max: 30, value_step: 1, unit: "fps" }),
        numeric(#{ name: "camera_bit_rate", cluster: "heimanClusterSpecial", attribute: "cameraBitRate", description: "Video bit rate (RTSP only; reference value 2048)", access: "ALL", entity_category: "config", value_min: 1, value_max: 65535, value_step: 1, unit: "kbps" }),
        numeric(#{ name: "camera_gop", cluster: "heimanClusterSpecial", attribute: "cameraGop", description: "GOP length in frames (RTSP only; reference value 15)", access: "ALL", entity_category: "config", value_min: 1, value_max: 65535, value_step: 1 }),
        binary(#{ name: "camera_audio_enable", value_on: [true, 1], value_off: [false, 0], cluster: "heimanClusterSpecial", attribute: "cameraAudioEnable", description: "Enable camera audio", access: "ALL", entity_category: "config" }),
        text(#{ name: "camera_rtsp_user", cluster: "heimanClusterSpecial", attribute: "cameraRtspUser", description: "Camera RTSP user name (1–32 bytes)", access: "ALL", entity_category: "config", validate: |value, meta| { camera_text(value, 32); rtsp_text(value, "RTSP user name"); } }),
        text(#{ name: "camera_rtsp_password", cluster: "heimanClusterSpecial", attribute: "cameraRtspPassword", description: "Camera RTSP password (1–64 bytes)", access: "ALL", entity_category: "config", validate: |value, meta| { camera_text(value, 64); rtsp_text(value, "RTSP password"); } }),
        text(#{ name: "wifi_ssid", cluster: "heimanClusterSpecial", attribute: "wifiSsid", description: "Name of the current Wi-Fi network (SSID; up to 32 bytes)", access: "ALL", entity_category: "config", validate: |value, meta| camera_text(value, 32) }),
        text(#{ name: "wifi_password", cluster: "heimanClusterSpecial", attribute: "wifiPassword", description: "Password for the current Wi-Fi network (up to 64 bytes)", access: "ALL", entity_category: "config", validate: |value, meta| camera_text(value, 64) }),
        text(#{ name: "wifi_ssid_candidate", cluster: "heimanClusterSpecial", attribute: "wifiSsidCandidate", description: "Name of the candidate Wi-Fi network (SSID; up to 32 bytes)", access: "ALL", entity_category: "config", validate: |value, meta| camera_text(value, 32) }),
        text(#{ name: "wifi_password_candidate", cluster: "heimanClusterSpecial", attribute: "wifiPasswordCandidate", description: "Password for the candidate Wi-Fi network (up to 32 bytes)", access: "ALL", entity_category: "config", validate: |value, meta| camera_text(value, 32) }),
        text(#{ name: "server_url", cluster: "heimanClusterSpecial", attribute: "serverAddress", description: "URL of the current camera server (up to 251 bytes)", access: "ALL", entity_category: "config", validate: |value, meta| camera_text(value, 251) }),
        text(#{ name: "server_url_candidate", cluster: "heimanClusterSpecial", attribute: "serverAddressCandidate", description: "URL of the candidate camera server (up to 251 bytes)", access: "ALL", entity_category: "config", validate: |value, meta| camera_text(value, 251) }),
        numeric(#{ name: "server_port", cluster: "heimanClusterSpecial", attribute: "serverPort", description: "Port of the camera server (0–65535)", access: "ALL", entity_category: "config", value_min: 0, value_max: 65535 }),
        enum_lookup(#{ name: "wifi_status", lookup: [["unconfigurated", 0], ["unconnected", 1], ["connected", 2], ["connection_timeout", 3]], cluster: "heimanClusterSpecial", attribute: "wifiStatus", description: "wifi status", access: "STATE_GET" }),
        enum_lookup(#{ name: "wifi_candidate_status", lookup: [["unconfigurated", 0], ["unconnected", 1], ["connected", 2], ["connection_timeout", 3]], cluster: "heimanClusterSpecial", attribute: "wifiCandidateStatus", description: "wifi candidate status", access: "STATE_GET" }),
        numeric(#{ name: "wifi_rssi", unit: "dBm", scale: #{ from: |v, meta| if v > 127 { v - 256 } else { v }, to: |v, meta| if v < 0 { v + 256 } else { v } }, value_min: -128, value_max: 127, cluster: "heimanClusterSpecial", attribute: "wifiRssi", description: "wifi rssi", access: "ALL" }),
        numeric(#{ name: "wifi_provisioning_status", cluster: "heimanClusterSpecial", attribute: "wifiProvisioningStatus", description: "Wi-Fi provisioning status", access: "ALL", entity_category: "config", value_min: 0, value_max: 255 }),
        enum_lookup(#{ name: "server_status", lookup: [["unconfigurated", 0], ["unconnected", 1], ["connected", 2], ["api_timeout", 3]], cluster: "heimanClusterSpecial", attribute: "serverStatus", description: "server status", access: "STATE_GET" }),
        enum_lookup(#{ name: "server_candidate_status", lookup: [["unconfigurated", 0], ["unconnected", 1], ["connected", 2], ["api_timeout", 3]], cluster: "heimanClusterSpecial", attribute: "serverCandidateStatus", description: "server candidate status", access: "STATE_GET" }),
        text(#{ name: "auth_token", cluster: "heimanClusterSpecial", attribute: "authToken", description: "Camera server authentication token", access: "ALL", entity_category: "config", validate: |value, meta| camera_text(value, 32) }),
        numeric(#{ name: "mcu_software_version", unit: "", scale: 1, value_min: 0, value_max: 255, cluster: "heimanClusterSpecial", attribute: "mcuSoftwareVersion", description: "version of mcu", access: "STATE_GET" }),
    ],
});
