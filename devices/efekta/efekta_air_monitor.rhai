// EFEKTA EFEKTA_Air_Monitor — CO2 smart monitor, AA battery
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_Air_Monitor").

device(#{
    zigbee_model: ["EFEKTA_Air_Monitor"],
    model: "EFEKTA_Air_Monitor",
    vendor: "EFEKTA",
    description: "CO2 smart monitor, AA battery",

    extend: [
        numeric(#{ name: "co2", cluster: "msCO2", label: "CO2", attribute: "measuredValue", reporting: false, description: "Measured value", unit: "ppm", scale: 1e-06, access: "STATE" }),
        battery(#{ percentage: true, low_status: true, voltage: false, percentage_reporting: false }),
        numeric(#{ name: "uptime", unit: "Hours", cluster: "genTime", attribute: "localTime", description: "Uptime", access: "STATE" }),
        numeric(#{ name: "report_delay", unit: "sec", value_min: 20, value_max: 1800, cluster: "genPowerCfg", attribute: #{ id: 513, type: 33 }, description: "Setting the sensor report delay. Setting the time in seconds (20-1800), by default 60 seconds", access: "STATE_SET" }),
        enum_lookup(#{ name: "power_mode", lookup: [["Fast", 1], ["Medium", 5], ["Slow", 10]], cluster: "genPowerCfg", attribute: #{ id: 513, type: 33 }, description: "Set power mode", access: "STATE_SET" }),
        binary(#{ name: "forced_recalibration", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 514, type: 16 }, description: "Start FRC (Perform Forced Recalibration of the CO2 Sensor)", access: "STATE_SET" }),
        numeric(#{ name: "manual_forced_recalibration", unit: "ppm", value_min: 0, value_max: 5000, cluster: "msCO2", attribute: #{ id: 519, type: 33 }, description: "Start Manual FRC (Perform Forced Recalibration of the CO2 Sensor)", access: "STATE_SET" }),
        binary(#{ name: "automatic_scal", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 1026, type: 16 }, description: "Automatic self calibration", access: "STATE_SET" }),
        binary(#{ name: "factory_reset_co2", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 518, type: 16 }, description: "Factory Reset CO2 sensor", access: "STATE_SET" }),
    ],
});
