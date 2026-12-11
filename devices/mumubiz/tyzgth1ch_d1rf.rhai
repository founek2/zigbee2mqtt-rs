// Mumubiz TYZGTH1CH-D1RF — Smart switch with temperature/humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TYZGTH1CH-D1RF").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS000F", manufacturer_name: "_TZ3218_7fiyo3kv" },
    ],
    model: "TYZGTH1CH-D1RF",
    vendor: "Mumubiz",
    description: "Smart switch with temperature/humidity sensor",

    extend: [
        tuya::base(),
        tuya::magic_packet(),
        tuya::on_off(#{ power_outage_memory: true, switch_type: false }),
        tuya::dp_binary(#{ name: "child_lock", type: 1, value_on: ["LOCK", true], value_off: ["UNLOCK", false], expose: e::child_lock(), dp: 111, send_command: "sendData" }),
        tuya::dp_numeric(#{ name: "temperature", type: 2, read_only: true, scale: 10, expose: e::temperature(), dp: 102, send_command: "sendData" }),
        tuya::dp_numeric(#{ name: "humidity", type: 2, read_only: true, expose: e::humidity(), dp: 103, send_command: "sendData" }),
        tuya::dp_numeric(#{ dp: 108, name: "temperature_calibration", type: 2, value_min: -10, value_max: 10, value_step: 0.1, unit: "°C", scale: 10, description: "Temperature calibration", send_command: "sendData" }),
        tuya::dp_numeric(#{ dp: 109, name: "humidity_calibration", type: 2, value_min: -10, value_max: 10, unit: "%", description: "Humidity calibration", send_command: "sendData" }),
        tuya::dp_numeric(#{ dp: 113, name: "temperature_sensitivity", type: 2, value_min: 0.1, value_max: 1, value_step: 0.1, unit: "°C", scale: 10, description: "Temperature sensitivity", send_command: "sendData" }),
        tuya::dp_numeric(#{ dp: 112, name: "humidity_sensitivity", type: 2, value_min: 1, value_max: 10, unit: "%", description: "Humidity sensitivity", send_command: "sendData" }),
        tuya::dp_binary(#{ name: "manual_mode", dp: 101, type: 4, value_on: ["ON", 1], value_off: ["OFF", 0], description: "Manual mode, ON = auto settings disabled, OFF = auto settings enabled", send_command: "sendData" }),
        local::dp_thzb_settings("sendData"),
    ],
});
