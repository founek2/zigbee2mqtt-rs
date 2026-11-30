// EFEKTA EFEKTA_eAir_Monitor — Smart digital carbon dioxide detector with e-ink display.
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_eAir_Monitor").

device(#{
    zigbee_model: ["EFEKTA_eAir_Monitor"],
    model: "EFEKTA_eAir_Monitor",
    vendor: "EFEKTA",
    description: "Smart digital carbon dioxide detector with e-ink display.",

    extend: [
        numeric(#{ name: "co2", cluster: "msCO2", label: "CO2", attribute: "measuredValue", reporting: false, description: "Measured value", unit: "ppm", scale: 1e-06, access: "STATE" }),
        battery(#{ percentage_reporting_config: false, low_status: true, voltage: false, voltage_reporting: false, voltage_reporting_config: false }),
        numeric(#{ name: "lifetime", unit: "Hours", cluster: "genTime", attribute: "standardTime", description: "lifetime", access: "STATE" }),
        enum_lookup(#{ name: "power_mode", lookup: [["Fast", 1], ["Medium", 5], ["Slow", 10]], cluster: "genPowerCfg", attribute: #{ id: 513, type: 33 }, description: "Set power mode", access: "STATE_SET" }),
        enum_lookup(#{ name: "invert_color", lookup: [["BW", 0], ["WB", 1]], cluster: "genPowerCfg", attribute: #{ id: 61444, type: 41 }, description: "Set color mode", access: "STATE_SET" }),
        binary(#{ name: "forced_recalibration", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 514, type: 16 }, description: "Start FRC (Perform Forced Recalibration of the CO2 Sensor)", access: "STATE_SET" }),
        numeric(#{ name: "manual_forced_recalibration", unit: "ppm", value_min: 0, value_max: 5000, cluster: "msCO2", attribute: #{ id: 519, type: 33 }, description: "Start Manual FRC (Perform Forced Recalibration of the CO2 Sensor)", access: "STATE_SET" }),
        binary(#{ name: "automatic_self_calibration", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 1026, type: 16 }, description: "Automatic self calibration", access: "STATE_SET" }),
        binary(#{ name: "factory_reset_co2", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 518, type: 16 }, description: "Factory Reset CO2 sensor", access: "STATE_SET" }),
    ],
});
