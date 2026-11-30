// EFEKTA Netuya_CO2_Smart_Box — CO2 Smart Monitor, rgb indicator, alarm, can control the relay
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "Netuya_CO2_Smart_Box").

device(#{
    zigbee_model: ["Netuya_CO2_Smart_Box", "Netuya_CO2_Smart_Box_PA"],
    model: "Netuya_CO2_Smart_Box",
    vendor: "EFEKTA",
    description: "CO2 Smart Monitor, rgb indicator, alarm, can control the relay",
    ota: true,

    extend: [
        identify(),
        numeric(#{ name: "co2", cluster: "msCO2", label: "CO2", attribute: "measuredValue", reporting: #{ min: 10, max: 600, change: 1e-06 }, description: "Measured value", unit: "ppm", scale: 1e-06, access: "STATE" }),
        numeric(#{ name: "lifetime", unit: "Hours", cluster: "genTime", attribute: #{ id: 409, type: 35 }, description: "Uptime", access: "STATE" }),
        light(#{ effect: false, power_on_behavior: false, configure_reporting: true, level_reporting_config: #{ min: 600, max: 3600, change: 1 } }),
        binary(#{ name: "night_onoff_backlight", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genLevelCtrl", attribute: #{ id: 1025, type: 16 }, description: "Complete shutdown of the backlight at night mode", access: "STATE_SET" }),
        numeric(#{ name: "night_on_backlight", unit: "Hr", value_min: 0, value_max: 23, cluster: "genLevelCtrl", attribute: #{ id: 1029, type: 32 }, description: "Night mode activation time", access: "STATE_SET" }),
        numeric(#{ name: "night_off_backlight", unit: "Hr", value_min: 0, value_max: 23, cluster: "genLevelCtrl", attribute: #{ id: 1030, type: 32 }, description: "Night mode deactivation time", access: "STATE_SET" }),
        binary(#{ name: "alarm", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 576, type: 16 }, description: "Enable alarm", access: "STATE_SET" }),
        numeric(#{ name: "alarm_volume", value_min: 0, value_max: 10, cluster: "msCO2", attribute: #{ id: 578, type: 32 }, description: "Set alarm volume", access: "STATE_SET" }),
        numeric(#{ name: "alarm_level", unit: "ppm", value_min: 400, value_max: 5000, cluster: "msCO2", attribute: #{ id: 577, type: 33 }, description: "Set alarm level", access: "STATE_SET" }),
        binary(#{ name: "calibration_mode", value_on: ["Auto", 1], value_off: ["Manual", 0], cluster: "msCO2", attribute: #{ id: 1026, type: 16 }, description: "Set calibration mode of the CO2 sensor", access: "STATE_SET" }),
        binary(#{ name: "forced_recalibration", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 514, type: 16 }, description: "Start FRC (Perform Forced Recalibration of the CO2 Sensor)", access: "STATE_SET" }),
        binary(#{ name: "factory_reset_co2", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 518, type: 16 }, description: "Factory Reset CO2 sensor", access: "STATE_SET" }),
        numeric(#{ name: "manual_forced_recalibration", unit: "ppm", value_min: 0, value_max: 5000, cluster: "msCO2", attribute: #{ id: 519, type: 33 }, description: "Start Manual FRC (Perform Forced Recalibration of the CO2 Sensor)", access: "STATE_SET" }),
        binary(#{ name: "invert_logic_onoff", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 549, type: 16 }, description: "Enable invert logic onoff", access: "STATE_SET" }),
        binary(#{ name: "enable_co2_gas", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 544, type: 16 }, description: "Enable CO2 Gas Control", access: "STATE_SET" }),
        numeric(#{ name: "high_co2_gas", unit: "ppm", value_min: 400, value_max: 5000, cluster: "msCO2", attribute: #{ id: 545, type: 33 }, description: "Setting High CO2 Gas Border", access: "STATE_SET" }),
        numeric(#{ name: "low_co2_gas", unit: "ppm", value_min: 400, value_max: 5000, cluster: "msCO2", attribute: #{ id: 546, type: 33 }, description: "Setting Low CO2 Gas Border", access: "STATE_SET" }),
    ],
});
