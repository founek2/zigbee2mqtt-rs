// Slacky-DIY RCS-ST16-z-SlD — Socket EKF with power monitoring with custom firmware
// Port of the zigbee-herdsman-converters definition (src/devices/slacky_diy.ts, "RCS-ST16-z-SlD").
// The commands of the custom cluster seMetering (resetEnergyMeters) are left out: nothing in the definition uses them.

import "local";

device(#{
    zigbee_model: ["RCS-ST16-z-SlD"],
    model: "RCS-ST16-z-SlD",
    vendor: "Slacky-DIY",
    description: "Socket EKF with power monitoring with custom firmware",
    ota: true,

    extend: [
        custom_cluster("seMetering", 1794, #{  }),
        custom_cluster("haElectricalMeasurement", 2820, #{ "customAdjustCurrent": #{ id: 61447, type: 57 }, "customAdjustVoltage": #{ id: 61448, type: 57 }, "customAdjustPower": #{ id: 61449, type: 57 } }),
        on_off(#{ power_on_behavior: true }),
        binary(#{ name: "key_lock", value_on: ["LOCK", 1], value_off: ["UNLOCK", 0], cluster: "genOnOff", attribute: #{ id: 61440, type: 16 }, description: "Key lock enable/disable" }),
        enum_lookup(#{ name: "led_control", lookup: [["off", 0], ["on", 1], ["on/off", 2], ["off/on", 3]], cluster: "genOnOff", attribute: #{ id: 61441, type: 48 }, description: "Led control" }),
        electricity_meter(#{ current: #{ divisor: 100 }, voltage: #{ divisor: 100 }, power: #{ divisor: 1 }, energy: #{ divisor: 1000000 } }),
        local::energy_reset(),
        binary(#{ name: "protect_control", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "haElectricalMeasurement", attribute: #{ id: 61445, type: 16 }, description: "Protection control enable/disable" }),
        binary(#{ name: "automatic_restart", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "haElectricalMeasurement", attribute: #{ id: 61446, type: 16 }, description: "Automatic restart enable/disable for voltage only" }),
        numeric(#{ name: "voltage_min", unit: "V", cluster: "haElectricalMeasurement", attribute: "rmsExtremeUnderVoltage", description: "Minimum voltage value", value_min: 0, value_max: 300, scale: 100 }),
        numeric(#{ name: "voltage_max", unit: "V", cluster: "haElectricalMeasurement", attribute: "rmsExtremeOverVoltage", description: "Maximum voltage value", value_min: 0, value_max: 300, scale: 100 }),
        numeric(#{ name: "current_max", unit: "A", cluster: "haElectricalMeasurement", attribute: #{ id: 61442, type: 33 }, description: "Maximum current value", scale: 100, value_min: 0, value_max: 16, value_step: 0.1 }),
        numeric(#{ name: "power_max", unit: "W", cluster: "haElectricalMeasurement", attribute: #{ id: 61443, type: 41 }, description: "Maximum power value", value_min: 0, value_max: 3600 }),
        numeric(#{ name: "time_reload", unit: "sec", cluster: "haElectricalMeasurement", attribute: #{ id: 61444, type: 33 }, description: "Reload time", value_min: 5, value_max: 60 }),
    ],
});
