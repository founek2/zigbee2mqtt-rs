// Slacky-DIY TS0201-z-SlD — Tuya temperature and humidity sensor with custom Firmware
// Port of the zigbee-herdsman-converters definition (src/devices/slacky_diy.ts, "TS0201-z-SlD").

device(#{
    zigbee_model: ["TS0201-z-SlD", "TS0201-z15-SlD", "TS0201-z21-SlD", "TS0201-z22-SlD", "TS0201-z23-SlD", "TS0201-z24-SlD", "TS0201-z28-SlD", "TS0201-z29-SlD"],
    model: "TS0201-z-SlD",
    vendor: "Slacky-DIY",
    description: "Tuya temperature and humidity sensor with custom Firmware",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2]] }),
        battery(#{ voltage: true, voltage_reporting: true, percentage_reporting_config: #{ min: 3600, max: 21600, change: 0 }, voltage_reporting_config: #{ min: 3600, max: 21600, change: 0 } }),
        temperature(#{ reporting: #{ min: 10, max: 3600, change: 10 } }),
        humidity(#{ reporting: #{ min: 10, max: 3600, change: 10 } }),
        numeric(#{ name: "temperature_offset", cluster: "msTemperatureMeasurement", attribute: #{ id: 61441, type: 41 }, unit: "°C", value_min: -5, value_max: 5, value_step: 0.1, scale: 100, description: "Offset to add/subtract to the inside temperature" }),
        numeric(#{ name: "humidity_offset", cluster: "msRelativeHumidity", attribute: #{ id: 61445, type: 41 }, unit: "%", value_min: -10, value_max: 10, value_step: 1, scale: 100, description: "Offset to add/subtract to the inside humidity" }),
        numeric(#{ name: "read_interval", cluster: "msTemperatureMeasurement", attribute: #{ id: 61440, type: 33 }, unit: "Sec", value_min: 5, value_max: 600, value_step: 1, description: "Sensors reading period" }),
        binary(#{ name: "enabling_repeat_command", cluster: "msTemperatureMeasurement", attribute: #{ id: 61449, type: 16 }, description: "Enables/disables repeat command", value_on: ["ON", 1], value_off: ["OFF", 0] }),
        binary(#{ name: "enabling_temperature_control", cluster: "msTemperatureMeasurement", attribute: #{ id: 61442, type: 16 }, description: "Enables/disables Tempearure control", value_on: ["ON", 1], value_off: ["OFF", 0] }),
        numeric(#{ name: "low_temperature", cluster: "msTemperatureMeasurement", attribute: #{ id: 61443, type: 41 }, unit: "°C", value_min: -40, value_max: 125, value_step: 0.1, scale: 100, description: "Temperature low turn-off limit" }),
        numeric(#{ name: "high_temperature", cluster: "msTemperatureMeasurement", attribute: #{ id: 61444, type: 41 }, unit: "°C", value_min: -40, value_max: 125, value_step: 0.1, scale: 100, description: "Temperature high turn-on limit" }),
        enum_lookup(#{ name: "temperature_actions", endpoint_name: "1", lookup: [["heat", 0], ["cool", 1]], cluster: "genOnOffSwitchCfg", attribute: "switchActions", description: "Heat or cool" }),
        binary(#{ name: "enabling_humidity_control", cluster: "msRelativeHumidity", attribute: #{ id: 61446, type: 16 }, description: "Enables/disables Humidity control", value_on: ["ON", 1], value_off: ["OFF", 0] }),
        numeric(#{ name: "low_humidity", cluster: "msRelativeHumidity", attribute: #{ id: 61447, type: 41 }, unit: "%", value_min: 1, value_max: 100, value_step: 1, scale: 100, description: "Humidity low turn-off limit" }),
        numeric(#{ name: "high_humidity", cluster: "msRelativeHumidity", attribute: #{ id: 61448, type: 41 }, unit: "%", value_min: 1, value_max: 100, value_step: 1, scale: 100, description: "Humidity high turn-on limit" }),
        enum_lookup(#{ name: "humidity_actions", endpoint_name: "2", lookup: [["wet", 0], ["dry", 1]], cluster: "genOnOffSwitchCfg", attribute: "switchActions", description: "Wet or dry" }),
    ],
});
