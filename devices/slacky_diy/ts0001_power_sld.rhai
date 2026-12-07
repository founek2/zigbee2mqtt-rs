// Slacky-DIY TS0001_power-SlD — Switch with power monitoring
// Port of the zigbee-herdsman-converters definition (src/devices/slacky_diy.ts, "TS0001_power-SlD").
// The commands of the custom cluster seMetering (resetEnergyMeters) are left out: nothing in the definition uses them.

import "local";

device(#{
    zigbee_model: ["TS0001_power-SlD"],
    model: "TS0001_power-SlD",
    vendor: "Slacky-DIY",
    description: "Switch with power monitoring",
    ota: true,

    extend: [
        on_off(#{ power_on_behavior: true }),
        commands_on_off(),
        local::local_action(),
        enum_lookup(#{ name: "switch_actions", lookup: [["off", 0], ["on", 1]], cluster: "genOnOffSwitchCfg", attribute: "switchActions", description: "Actions switch" }),
        enum_lookup(#{ name: "switch_type", lookup: [["toggle", 0], ["momentary", 1], ["multifunction", 2]], cluster: "genOnOffSwitchCfg", attribute: #{ id: 61440, type: 48 }, description: "Switch 1 type" }),
        enum_lookup(#{ name: "operation_mode", lookup: [["control_relay", 0], ["decoupled", 1]], cluster: "genOnOffSwitchCfg", attribute: #{ id: 61441, type: 48 }, reporting: #{ min: 0, max: 65000, change: 0 }, description: "Relay decoupled" }),
        electricity_meter(#{ current: #{ divisor: 100 }, voltage: #{ divisor: 100 }, power: #{ divisor: 1 }, energy: #{ divisor: 100 }, ac_frequency: #{ divisor: 100 } }),
        custom_cluster("seMetering", 1794, #{  }),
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
