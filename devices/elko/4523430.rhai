// ELKO 4523430 — ESH Plus Super TR RF PH
// Port of the zigbee-herdsman-converters definition (src/devices/elko.ts, "4523430").

import "local";

device(#{
    zigbee_model: ["Super TR"],
    model: "4523430",
    vendor: "ELKO",
    description: "ESH Plus Super TR RF PH",

    extend: [
        custom_cluster("hvacThermostat", 513, #{ "elkoLoad": #{ id: 1025, type: 33 }, "elkoDisplayText": #{ id: 1026, type: 66 }, "elkoSensor": #{ id: 1027, type: 48 }, "elkoRegulatorTime": #{ id: 1028, type: 32 }, "elkoRegulatorMode": #{ id: 1029, type: 16 }, "elkoPowerStatus": #{ id: 1030, type: 16 }, "elkoDateTime": #{ id: 1031, type: 65 }, "elkoMeanPower": #{ id: 1032, type: 33 }, "elkoExternalTemp": #{ id: 1033, type: 41 }, "elkoNightSwitching": #{ id: 1041, type: 16 }, "elkoFrostGuard": #{ id: 1042, type: 16 }, "elkoChildLock": #{ id: 1043, type: 16 }, "elkoMaxFloorTemp": #{ id: 1044, type: 32 }, "elkoRelayState": #{ id: 1045, type: 16 }, "elkoVersion": #{ id: 1046, type: 65 }, "elkoCalibration": #{ id: 1047, type: 40 }, "elkoLastMessageId": #{ id: 1048, type: 32 }, "elkoLastMessageStatus": #{ id: 1049, type: 32 } }),
        local::elko_thermostat(#{ setpoints: #{ values: #{ "occupiedHeatingSetpoint": #{ "min": 5, "max": 40, "step": 1 } } } }),
        text(#{ name: "display_text", cluster: "hvacThermostat", attribute: "elkoDisplayText", description: "Displayed text on thermostat display (zone). Max 14 characters", access: "ALL", entity_category: "config", validate: |value, meta| {
                assert_string(value);
                if value.len() > 14 {
                    throw "Length of text is greater than 14";
                }
            } }),
        numeric(#{ name: "load", cluster: "hvacThermostat", attribute: "elkoLoad", description: "Load in W when heating is on (between 0-2300 W). The thermostat uses the value as input to the mean_power calculation.", entity_category: "config", access: "ALL", unit: "W", reporting: #{ min: 0, max: "1_HOUR", change: 1 }, value_min: 0, value_max: 2300 }),
        binary(#{ name: "regulator_mode", cluster: "hvacThermostat", attribute: "elkoRegulatorMode", description: "Device in regulator or thermostat mode.", entity_category: "config", access: "ALL", reporting: #{ min: 0, max: "1_HOUR", change: () }, value_on: ["regulator", 1], value_off: ["thermostat", 0] }),
        numeric(#{ name: "regulator_time", cluster: "hvacThermostat", attribute: "elkoRegulatorTime", description: "When device is in regulator mode this controls the time between each in/out connection. When device is in thermostat mode this controls the  time between each in/out switch when measured temperature is within +-0.5 °C set temperature. Choose a long time for (slow) concrete floors and a short time for (quick) wooden floors.", entity_category: "config", access: "ALL", reporting: #{ min: 0, max: "1_HOUR", change: 1 }, unit: "min", value_min: 5, value_max: 20 }),
        enum_lookup(#{ name: "sensor", cluster: "hvacThermostat", attribute: "elkoSensor", description: "Select temperature sensor to use", entity_category: "config", reporting: #{ min: "MIN", max: "MAX", change: () }, lookup: [["air", 0], ["floor", 1], ["supervisor_floor", 3]] }),
        numeric(#{ name: "floor_temp", cluster: "hvacThermostat", attribute: "elkoExternalTemp", description: "Current temperature measured on the external sensor (floor)", access: "STATE_GET", unit: "°C", reporting: #{ min: 0, max: 3600, change: 10 }, scale: 100 }),
        numeric(#{ name: "max_floor_temp", cluster: "hvacThermostat", attribute: "elkoMaxFloorTemp", description: "Set max floor temperature (between 20-35 °C) when \"supervisor_floor\" is set", entity_category: "config", access: "ALL", reporting: #{ min: 0, max: 3600, change: 1 }, unit: "°C", value_min: 20, value_max: 35 }),
        numeric(#{ name: "mean_power", cluster: "hvacThermostat", attribute: "elkoMeanPower", description: "Reports average power usage last 10 minutes", access: "STATE_GET", unit: "W", reporting: #{ min: 0, max: 3600, change: 5 } }),
        binary(#{ name: "child_lock", cluster: "hvacThermostat", attribute: "elkoChildLock", description: "Enables/disables physical input on the device", access: "ALL", reporting: #{ min: 0, max: 3600, change: () }, value_on: ["lock", 1], value_off: ["unlock", 0] }),
        binary(#{ name: "frost_guard", cluster: "hvacThermostat", attribute: "elkoFrostGuard", description: "When frost guard is ON, it is activated when the thermostat is switched OFF with the ON/OFF button.At the same time, the display will fade and the text \"Frostsikring x °C\" appears in the display and remains until the thermostat is switched on again.", entity_category: "config", access: "ALL", reporting: #{ min: 0, max: 3600, change: () }, value_on: ["on", 1], value_off: ["off", 0] }),
        binary(#{ name: "night_switching", cluster: "hvacThermostat", attribute: "elkoNightSwitching", description: "Turn on or off night setting.", entity_category: "config", access: "ALL", reporting: #{ min: 0, max: 3600, change: () }, value_on: ["on", 1], value_off: ["off", 0] }),
        force_power_source("Mains (single phase)"),
    ],
});
