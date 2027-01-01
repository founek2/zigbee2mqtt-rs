// HZC Electric T000R_ZG — Thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/hzc_electric.ts, "T000R_ZG").

device(#{
    zigbee_model: ["T000R_ZG"],
    model: "T000R_ZG",
    vendor: "HZC Electric",
    description: "Thermostat",
    // herdsman meta.timeout: requests of the generic write / command / reset wait 30 s
    timeout: 30000,

    extend: [
        custom_cluster("hzcWindow", 57344, #{ "windowCheck": #{ id: 0, type: 16, write: true }, "windowStatus": #{ id: 1, type: 16 } }),
        custom_cluster("hzcValue", 57345, #{ "valueSwitch": #{ id: 1, type: 16, write: true }, "controlType": #{ id: 2, type: 48, write: true, max: 255 }, "valueOpening": #{ id: 3, type: 32, write: true, max: 255 }, "scaleSwitch": #{ id: 4, type: 16, write: true }, "boostSwitch": #{ id: 5, type: 16, write: true }, "boostCountdown": #{ id: 6, type: 32, write: true, max: 255 }, "workMode": #{ id: 7, type: 48, write: true, max: 255 } }),
        thermostat(#{ local_temperature_calibration: #{ values: #{ "min": -9, "max": 9, "step": 0.5 } }, setpoints: #{ values: #{ "occupiedHeatingSetpoint": #{ "min": 5, "max": 40, "step": 0.5 } } }, system_mode: #{ values: ["heat", "off"] } }),
        battery(),
        enum_lookup(#{ name: "work_mode", cluster: "hzcValue", attribute: "workMode", description: "Work mode", lookup: [["manual", 0], ["program", 1], ["holiday", 2], ["comfortable", 3], ["eco", 4], ["off", 5]], reporting: #{ min: "MIN", max: "1_HOUR", change: 0 } }),
        binary(#{ name: "window_status", cluster: "hzcWindow", attribute: "windowStatus", description: "Indicates if an open window is detected", value_on: [true, 1], value_off: [false, 0], access: "STATE_GET", reporting: #{ min: "MIN", max: "1_HOUR", change: 0 } }),
        binary(#{ name: "window_check", cluster: "hzcWindow", attribute: "windowCheck", description: "Enable open window detection", value_on: ["ON", 1], value_off: ["OFF", 0], entity_category: "config", reporting: #{ min: "MIN", max: "1_HOUR", change: 0 } }),
        binary(#{ name: "boost_switch", cluster: "hzcValue", attribute: "boostSwitch", description: "Boost", value_on: ["ON", 1], value_off: ["OFF", 0], reporting: #{ min: "MIN", max: "1_HOUR", change: 0 } }),
        numeric(#{ name: "boost_countdown", cluster: "hzcValue", attribute: "boostCountdown", description: "Boost duration", value_min: 1, value_max: 90, entity_category: "config", reporting: #{ min: "MIN", max: "1_HOUR", change: 1 } }),
        binary(#{ name: "value_switch", cluster: "hzcValue", attribute: "valueSwitch", description: "Value switch", value_on: ["ON", 1], value_off: ["OFF", 0], reporting: #{ min: "MIN", max: "1_HOUR", change: 0 } }),
        enum_lookup(#{ name: "control_type", cluster: "hzcValue", attribute: "controlType", description: "Control type", lookup: [["PDPID", 0], ["NF", 1]], entity_category: "config", reporting: #{ min: "MIN", max: "1_HOUR", change: 0 } }),
        numeric(#{ name: "value_opening", cluster: "hzcValue", attribute: "valueOpening", description: "Value opening", scale: 10, value_min: 0, value_max: 10, reporting: #{ min: "MIN", max: "1_HOUR", change: 1 } }),
        binary(#{ name: "scale_switch", cluster: "hzcValue", attribute: "scaleSwitch", description: "Scale switch", value_on: ["ON", 1], value_off: ["OFF", 0], entity_category: "config", reporting: #{ min: "MIN", max: "1_HOUR", change: 0 } }),
        binary(#{ name: "frost", cluster: "hvacThermostat", attribute: #{ id: 32769, type: 16 }, description: "Frost protection", value_on: ["ON", 1], value_off: ["OFF", 0], entity_category: "config", reporting: #{ min: "MIN", max: "1_HOUR", change: 0 } }),
        numeric(#{ name: "frost_temp", cluster: "hvacThermostat", attribute: #{ id: 36864, type: 32 }, description: "Frost protection temperature", unit: "°C", scale: 10, value_min: 5, value_max: 10, value_step: 0.5, entity_category: "config", reporting: #{ min: "MIN", max: "1_HOUR", change: 1 } }),
        binary(#{ name: "keypad_lockout", cluster: "hvacUserInterfaceCfg", attribute: "keypadLockout", description: "Keypad lockout", value_on: ["LOCK", 1], value_off: ["UNLOCK", 0], entity_category: "config", reporting: #{ min: "MIN", max: "1_HOUR", change: 0 } }),
        enum_lookup(#{ name: "display_mode", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 32768, type: 48 }, description: "Display orientation", lookup: [["forward", 0], ["reverse", 1]], entity_category: "config", reporting: #{ min: "MIN", max: "1_HOUR", change: 0 } }),
        numeric(#{ name: "holiday_time", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 32770, type: 32 }, description: "Holiday mode duration", unit: "d", value_min: 1, value_max: 99, entity_category: "config", reporting: #{ min: "MIN", max: "1_HOUR", change: 1 } }),
        binary(#{ name: "auto_time", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 32772, type: 16 }, description: "Enable automatic time sync", value_on: ["ON", 1], value_off: ["OFF", 0], entity_category: "config", reporting: #{ min: "MIN", max: "1_HOUR", change: 0 } }),
        // the device time: local seconds since 1970
        extend(#{ configure: [zcl::write_local_time("hvacThermostat", 32779, "uint32", #{ epoch: 1970, endpoint: 1 })] }),
    ],
});
