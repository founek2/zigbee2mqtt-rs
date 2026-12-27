// CTM Lyng mTouch_One — mTouch One OP, touch thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/ctm.ts, "mTouch_One").

fn from_attributes(data) {
    let result = #{};
    if data.ctmLoad != () { result.load = data.ctmLoad; }
    if data.ctmDisplayText != () { result.display_text = data.ctmDisplayText; }
    if data.ctmRegulatorMode != () { result.regulator_mode = if js_truthy(data.ctmRegulatorMode) { "regulator" } else { "thermostat" }; }
    if data.ctmPowerStatus != () { result.power_status = on_off(data.ctmPowerStatus); }
    if data.ctmMeanPower != () { result.mean_power = data.ctmMeanPower; }
    if data.ctmFloorTemp != () { result.floor_temp = precision_round(data.ctmFloorTemp, 2) / 100.0; }
    if data.ctmFrostGuard != () { result.frost_guard = on_off(data.ctmFrostGuard); }
    if data.ctmChildLock != () { result.child_lock = if js_truthy(data.ctmChildLock) { "LOCK" } else { "UNLOCK" }; }
    if data.ctmRelayState != () { result.running_state = if js_truthy(data.ctmRelayState) { "heat" } else { "idle" }; }
    if data.ctmRegulatorSetpoint != () { result.regulator_setpoint = data.ctmRegulatorSetpoint; }
    if data.ctmRegulationMode != () {
        result.regulation_mode = get_from_lookup(data.ctmRegulationMode, #{ "0": "thermostat", "1": "regulator", "2": "zzilent" });
    }
    if data.ctmOperationMode != () {
        result.preset = get_from_lookup(data.ctmOperationMode, #{ "0": "off", "1": "away", "2": "sleep", "3": "home" });
        result.system_mode = get_from_lookup(data.ctmOperationMode, #{ "0": "off", "1": "off", "2": "off", "3": "heat" });
    }
    if data.ctmExternalTemp != () { result.external_temp = precision_round(data.ctmExternalTemp, 2) / 100.0; }
    if data.ctmAirTemp != () { result.air_temp = precision_round(data.ctmAirTemp, 2) / 100.0; }
    result
}

const ON_OFF = [["OFF", 0], ["ON", 1]];

fn write_setting(key, value) {
    let c = "hvacThermostat";
    switch key {
        "load" => [zcl::write(c, 1025, "uint16", value)],
        "display_text" => [zcl::write(c, 1026, "char_str", value)],
        "regulator_mode" => [zcl::write(c, 1029, "bool", get_from_lookup(value, [["thermostat", 0], ["regulator", 1]]))],
        "power_status" => [zcl::write(c, 1030, "bool", get_from_lookup(value, global::ON_OFF))],
        // off is the power status, heat the operation mode; any other mode is ignored
        "system_mode" => switch value {
            "off" => [zcl::write(c, 1030, "bool", 0)],
            "heat" => [zcl::write(c, 1058, "uint8", 3)],
            _ => [],
        },
        "frost_guard" => [zcl::write(c, 1042, "bool", get_from_lookup(value, global::ON_OFF))],
        "regulator_setpoint" => [zcl::write(c, 1056, "uint8", value)],
        "regulation_mode" => [zcl::write(c, 1057, "uint8", get_from_lookup(value, [["thermostat", 0], ["regulator", 1], ["zzilent", 2]]))],
        "weekly_timer" => [zcl::write(c, 1060, "bool", get_from_lookup(value, global::ON_OFF))],
    }
}

fn read_setting(key) {
    let attribute = switch key {
        "load" => "ctmLoad",
        "display_text" => "ctmDisplayText",
        "regulator_mode" => "ctmRegulatorMode",
        "power_status" => "ctmPowerStatus",
        "frost_guard" => "ctmFrostGuard",
        "regulator_setpoint" => "ctmRegulatorSetpoint",
        "regulation_mode" => "ctmRegulationMode",
        "system_mode" => "ctmOperationMode",
        "mean_power" => "ctmMeanPower",
        "floor_temp" => "ctmFloorTemp",
        "running_state" => "ctmRelayState",
        "external_temp" => "ctmExternalTemp",
        "air_temp" => "ctmAirTemp",
        // weekly_timer
        _ => throw `Unhandled key tzLocal.ctm_thermostat.convertGet ${key}`,
    };
    [zcl::read("hvacThermostat", [attribute])]
}

device(#{
    zigbee_model: ["mTouch One"],
    model: "mTouch_One",
    vendor: "CTM Lyng",
    description: "mTouch One OP, touch thermostat",
    ota: true,

    exposes: [
        e::child_lock(),
        e::climate().with_setpoint("occupied_heating_setpoint", 5, 40, 1, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["off", "heat"], access::ALL, "Mode of this device").with_preset(["off", "away", "sleep", "home"], "Mode of this device (similar to system_mode)").with_running_state(["idle", "heat"], access::STATE_GET, "The current running state"),
        e::numeric("load", access::ALL).with_unit("W").with_description("Load in W when heating is on (between 0-3600 W). The thermostat uses the value as input to the mean_power calculation.").with_value_min(0).with_value_max(3600),
        e::text("display_text", access::ALL).with_description("Displayed text on thermostat display (zone). Max 19 characters"),
        e::binary("regulator_mode", access::ALL, "regulator", "thermostat").with_description("Device in regulator or thermostat mode."),
        e::numeric("mean_power", access::STATE_GET).with_unit("W").with_description("Reports average power usage last 10 minutes"),
        e::numeric("floor_temp", access::STATE_GET).with_unit("°C").with_description("Current temperature measured from the floor sensor"),
        e::binary("frost_guard", access::ALL, "ON", "OFF").with_description("When frost guard is ON, it is activated when the thermostat is switched OFF with the ON/OFF button.At the same time, the display will fade and the text \"Frostsikring x °C\" appears in the display and remains until the thermostat is switched on again."),
        e::numeric("regulator_setpoint", access::ALL).with_unit("%").with_description("Setpoint in %, use only when the thermostat is in regulator mode.").with_value_min(1).with_value_max(99),
        e::numeric("air_temp", access::STATE_GET).with_unit("°C").with_description("Current temperature measured from the air sensor"),
    ],

    from_zigbee: [
        fz::thermostat(),
        // fzLocal.ctm_thermostat
        #{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| from_attributes(msg.data) },
    ],
    to_zigbee: [
        tz::thermostat_occupied_heating_setpoint(),
        tz::thermostat_local_temperature(),
        // tzLocal.ctm_thermostat: the device reports what it took, so no state
        #{ key: ["load", "display_text", "regulator_mode", "power_status", "system_mode", "frost_guard", "regulator_setpoint", "regulation_mode", "weekly_timer"],
           convert_set: |key, value, meta| #{ actions: write_setting(key, value) },
           convert_get: |key, meta| read_setting(key) },
        #{ key: ["preset"],
           convert_set: |key, value, meta| #{ actions: [zcl::write("hvacThermostat", 1058, "uint8", get_from_lookup(value, [["off", 0], ["away", 1], ["sleep", 2], ["home", 3]]))] } },
        #{ key: ["child_lock"],
           convert_set: |key, value, meta| #{ actions: [zcl::write("hvacThermostat", 1043, "bool", get_from_lookup(value, [["UNLOCK", 0], ["LOCK", 1]]))] } },
        #{ key: ["mean_power", "floor_temp", "running_state", "external_temp", "air_temp"], convert_get: |key, meta| read_setting(key) },
    ],

    extend: [
        custom_cluster("hvacThermostat", 513, #{ "ctmLoad": #{ id: 1025, type: 33, write: true, max: 65535 }, "ctmDisplayText": #{ id: 1026, type: 66, write: true }, "ctmSensor": #{ id: 1027, type: 48, write: true, max: 255 }, "ctmRegulatorMode": #{ id: 1029, type: 16, write: true }, "ctmPowerStatus": #{ id: 1030, type: 16, write: true }, "ctmMeanPower": #{ id: 1032, type: 33 }, "ctmFloorTemp": #{ id: 1033, type: 41 }, "ctmNightSwitching": #{ id: 1041, type: 16, write: true }, "ctmFrostGuard": #{ id: 1042, type: 16, write: true }, "ctmChildLock": #{ id: 1043, type: 16, write: true }, "ctmMaxFloorTemp": #{ id: 1044, type: 32, write: true, max: 255 }, "ctmRelayState": #{ id: 1045, type: 16 }, "ctmRegulatorSetpoint": #{ id: 1056, type: 32, write: true }, "ctmRegulationMode": #{ id: 1057, type: 32, write: true }, "ctmOperationMode": #{ id: 1058, type: 32, write: true }, "ctmMaxFloorGuard": #{ id: 1059, type: 16, write: true }, "ctmWeeklyTimer": #{ id: 1060, type: 16, write: true }, "ctmFrostGuardSetpoint": #{ id: 1061, type: 32, write: true }, "ctmExternalTemp": #{ id: 1062, type: 41 }, "ctmExternalSensorSource": #{ id: 1064, type: 33, write: true }, "ctmAirTemp": #{ id: 1065, type: 41 }, "ctmFloorSensorError": #{ id: 1067, type: 16 }, "ctmAirSensorError": #{ id: 1068, type: 16 } }),
    ],

    configure: [
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::read("hvacThermostat", ["localTemp", "occupiedHeatingSetpoint"], #{ endpoint: 1 }),
        zcl::read("hvacThermostat", ["ctmLoad", "ctmDisplayText", "ctmRegulatorMode", "ctmMeanPower", "ctmFloorTemp"], #{ endpoint: 1 }),
        zcl::read("hvacThermostat", ["ctmFrostGuard", "ctmChildLock", "ctmRegulatorSetpoint", "ctmOperationMode", "ctmAirTemp"], #{ endpoint: 1 }),
        reporting::thermostat_temperature(#{ endpoint: 1 }),
        reporting::thermostat_occupied_heating_setpoint(#{ endpoint: 1 }),
        zcl::report("hvacThermostat", "ctmRegulatorMode", 1, 65000, 0, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "ctmMeanPower", 0, 3600, 5, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "ctmFloorTemp", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "ctmFrostGuard", 0, 65000, 0, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "ctmChildLock", 0, 65000, 0, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "ctmRegulatorSetpoint", 0, 3600, 1, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "ctmOperationMode", 0, 3600, 1, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "ctmAirTemp", 0, 3600, 10, #{ endpoint: 1 }),
    ],
});
