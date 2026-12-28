// Danfoss 014G2461 — Ally thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/danfoss.ts, "014G2461").

import "local";

// constants.danfossAllySystemStatusCode
const SYSTEM_STATUS = [
    [0, "top_pcb_sensor_error"], [1, "side_pcb_sensor_error"], [2, "non_volatile_memory_error"], [3, "unknown_hw_error"],
    [5, "motor_error"], [7, "invalid_internal_communication"], [9, "invalid_clock_information"],
    [11, "radio_communication_error"], [12, "encoder_jammed"], [13, "low_battery"], [14, "critical_low_battery"],
];

// --- danfossExtend.danfossThermostat ---

fn limit(name, description) {
    e::numeric(name, access::ALL).with_unit("°C").with_description(description).with_value_min(5).with_value_max(35).with_value_step(0.5)
}

fn thermostat_exposes() {
    [
        e::climate().with_local_temperature(access::STATE_GET, "Current temperature measured on the device")
            .with_setpoint("occupied_heating_setpoint", 5, 35, 0.5, access::ALL)
            .with_system_mode(["heat"], access::ALL, "Mode of this device")
            .with_pi_heating_demand(access::STATE)
            .with_running_state(["idle", "heat"], access::STATE_GET, "Running state based on danfossOutputStatus and danfossHeatRequired"),
        limit("max_heat_setpoint_limit", "Maximum Heating set point limit"),
        limit("min_heat_setpoint_limit", "Minimum Heating set point limit"),
        e::enum_("programming_operation_mode", access::ALL, ["setpoint", "schedule", "schedule_with_preheat", "eco"]).with_description("Controls how programming affects the thermostat. Possible values: setpoint (only use specified setpoint), schedule (follow programmed setpoint schedule), schedule_with_preheat (follow programmed setpoint schedule with pre-heating). Changing this value does not clear programmed schedules."),
        limit("occupied_heating_setpoint_scheduled", "Scheduled change of the setpoint. Alternative method for changing the setpoint. In contrast to occupied heating setpoint it does not trigger an aggressive response from the actuator. (more suitable for scheduled changes)"),
    ]
}

// The setpoint by Danfoss's command, sent twice when it isn't a scheduled change; the device
// reports the setpoint it took, so no state
fn tz_setpoint() {
    #{ key: ["occupied_heating_setpoint", "occupied_heating_setpoint_scheduled"],
       convert_set: |key, value, meta| {
           assert_number(value, key);
           let scheduled = key == "occupied_heating_setpoint_scheduled";
           let payload = #{ setpointType: if scheduled { 0 } else { 1 }, setpoint: math_round(value * 2) * 50 };
           let command = zcl::command("hvacThermostat", "danfossSetpointCommand", payload, #{ manufacturer_code: 0x1246 });
           #{ actions: if scheduled { [command] } else { [command, command] } }
       },
       convert_get: |key, meta| [zcl::read("hvacThermostat", ["occupiedHeatingSetpoint"])] }
}

fn fz_heating() {
    #{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let result = #{};
           let heating = msg.data.danfossOutputStatus ?? msg.data.danfossHeatRequired;
           if heating != () { result.running_state = if heating == 1 { "heat" } else { "idle" }; }
           if msg.data.occupiedHeatingSetpoint != () {
               let value = precision_round(msg.data.occupiedHeatingSetpoint, 2) / 100.0;
               result.occupied_heating_setpoint = value;
               result.occupied_heating_setpoint_scheduled = value;
           }
           result
       } }
}

// --- danfossExtend.danfossTriggerTime2 ---

fn trigger_time() {
    extend(#{
        exposes: [e::text("trigger_time", access::ALL).with_description("Exercise trigger time. Format: 'HH:MM' (e.g., '14:30'). Send 'undefined' to disable. Note: during DST, the valve may exercise earlier than configured due to a firmware limitation (the TRV uses standard time instead of wall-clock time)").with_category("config")],
        from_zigbee: [#{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let v = msg.data.danfossTriggerTime;
                if v == () { return (); }
                #{ trigger_time: if v == 65535 { "undefined" } else { `${js_string(v / 60).pad_start(2, "0")}:${js_string(v % 60).pad_start(2, "0")}` } }
            } }],
        to_zigbee: [#{ key: ["trigger_time"],
            convert_set: |key, value, meta| {
                let minutes = 65535;
                if type_of(value) == "string" && value.to_lower() != "undefined" {
                    let parts = value.split(":").map(|p| js_number(p));
                    if parts.some(|p| p.is_nan) { throw `Invalid time format for trigger_time: '${value}'. Please use 'HH:MM'.`; }
                    // without minutes herdsman computes NaN, which is written as 0
                    minutes = if parts.len() < 2 { 0 } else { parts[0] * 60 + parts[1] };
                }
                #{ actions: [zcl::write("hvacThermostat", [["danfossTriggerTime", minutes]], #{ manufacturer_code: 0x1246 })], state: #{ trigger_time: value } }
            },
            convert_get: |key, meta| [zcl::read("hvacThermostat", ["danfossTriggerTime"], #{ manufacturer_code: 0x1246 })] }],
    })
}

// --- danfossExtend.danfossWeeklySchedule ---

const DAYS = ["sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday"];

fn day_bit(key) { 1 << global::DAYS.index_of(key.sub_string("schedule_".len())) }

// The TRV sends one getWeeklyScheduleRsp per requested day, so don't wait for a response
fn read_schedule(days, endpoint) {
    let options = #{ disable_response: true };
    if endpoint != () { options.endpoint = endpoint; }
    zcl::command("hvacThermostat", "getWeeklySchedule", #{ daystoreturn: days, modetoreturn: 1 }, options)
}

fn parse_transition(text) {
    let m = regex_match(`^(\d{1,2}):(\d{2})\/(\d+(\.\d+)?)$`, text);
    if m == () { throw `Invalid transition '${text}', expected format HH:MM/temperature`; }
    #{ transitionTime: parse_int(m[1]) * 60 + parse_int(m[2]), heatSetpoint: math_round(js_number(m[3]) * 100) }
}

fn schedule_text(transitions) {
    join(transitions.map(|t| `${js_string(t.transitionTime / 60).pad_start(2, "0")}:${js_string(t.transitionTime % 60).pad_start(2, "0")}/${js_string(t.heatSetpoint / 100.0)}`), " ")
}

fn weekly_schedule() {
    extend(#{
        exposes: global::DAYS.map(|day| e::text(`schedule_${day}`, access::ALL).with_description(`Schedule for ${day}, up to 6 transitions, e.g. "06:00/21 22:00/17"`)),
        from_zigbee: [#{ cluster: "hvacThermostat", types: ["commandGetWeeklyScheduleRsp"],
            convert: |msg, meta| {
                let schedule = schedule_text(msg.data.transitions);
                let result = #{};
                for (day, i) in global::DAYS {
                    if (msg.data.dayofweek & (1 << i)) != 0 { result[`schedule_${day}`] = schedule; }
                }
                result
            } }],
        to_zigbee: [#{ key: global::DAYS.map(|day| `schedule_${day}`),
            convert_set: |key, value, meta| {
                assert_string(value, key);
                let transitions = [];
                for text in value.split(" ") { if text != "" { transitions.push(parse_transition(text)); } }
                let payload = #{ dayofweek: day_bit(key), numoftrans: transitions.len(), mode: 1, transitions: transitions };
                let state = #{};
                state[key] = value;
                #{ actions: [zcl::command("hvacThermostat", "setWeeklySchedule", payload, #{ send_policy: "keep-payload" })], state: state }
            },
            convert_get: |key, meta| [read_schedule(day_bit(key), ())] }],
        configure: [read_schedule(0x7f, 1)],
    })
}

device(#{
    zigbee_model: ["eTRV0100", "eTRV0101", "eTRV0103", "TRV001", "TRV003", "eT093WRO", "eT093WRG"],
    model: "014G2461",
    vendor: "Danfoss",
    description: "Ally thermostat",
    white_label: [
        #{ vendor: "Danfoss", model: "014G2463" },
        #{ vendor: "Hive", model: "UK7004240", description: "Radiator valve", fingerprint: [#{ model_id: "TRV001" }, #{ model_id: "TRV003" }] },
        #{ vendor: "Popp", model: "701721", description: "Smart thermostat", fingerprint: [#{ model_id: "eT093WRO" }, #{ model_id: "eT093WRG" }] },
    ],
    ota: true,

    exposes: [
        e::text("system_status_code", access::STATE_GET).with_description("Diagnostic error codes (e.g. 'invalid_clock_information,low_battery'). 'ok' when no errors.").with_category("diagnostic"),
    ],

    from_zigbee: [
        fz::thermostat_weekly_schedule(),
        // fzLocal.danfoss_system_status_code: the bits set, by name
        #{ cluster: "haDiagnostic", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let code = msg.data.danfossSystemStatusCode;
               if code == () { return #{}; }
               let errors = global::SYSTEM_STATUS.filter(|s| (code & (1 << s[0])) != 0).map(|s| s[1]);
               #{ system_status_code: if errors.is_empty() { "ok" } else { join(errors, ",") } }
           } },
    ],
    to_zigbee: [
        tz::thermostat_weekly_schedule(),
        tz::thermostat_clear_weekly_schedule(),
        local::tz_read("system_status_code", "haDiagnostic", "danfossSystemStatusCode"),
        // tzLocal.danfoss_preheat_command: a forced preheat
        #{ key: ["preheat_command"],
           convert_set: |key, value, meta| {
               assert_object(value);
               #{ actions: [zcl::command("hvacThermostat", "danfossPreHeatCommand", #{ type: 0, timestamp: value.timestamp }, #{ manufacturer_code: 0x1246 })] }
           } },
    ],

    extend: [
        custom_cluster("hvacThermostat", 513, #{ "danfossWindowOpenInternal": #{ id: 16384, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossWindowOpenExternal": #{ id: 16387, type: 16, manufacturer_code: 4678, write: true }, "danfossDayOfWeek": #{ id: 16400, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossTriggerTime": #{ id: 16401, type: 33, manufacturer_code: 4678, write: true, max: 65535 }, "danfossMountedModeActive": #{ id: 16402, type: 16, manufacturer_code: 4678, write: true }, "danfossMountedModeControl": #{ id: 16403, type: 16, manufacturer_code: 4678, write: true }, "danfossThermostatOrientation": #{ id: 16404, type: 16, manufacturer_code: 4678, write: true }, "danfossExternalMeasuredRoomSensor": #{ id: 16405, type: 41, manufacturer_code: 4678, write: true, min: -32768, max: 32767 }, "danfossRadiatorCovered": #{ id: 16406, type: 16, manufacturer_code: 4678, write: true }, "danfossAlgorithmScaleFactor": #{ id: 16416, type: 32, manufacturer_code: 4678, write: true, max: 255 }, "danfossHeatAvailable": #{ id: 16432, type: 16, manufacturer_code: 4678, write: true }, "danfossHeatRequired": #{ id: 16433, type: 16, manufacturer_code: 4678, write: true }, "danfossLoadBalancingEnable": #{ id: 16434, type: 16, manufacturer_code: 4678, write: true }, "danfossLoadRoomMean": #{ id: 16448, type: 41, manufacturer_code: 4678, write: true, min: -32768, max: 32767 }, "danfossLoadEstimate": #{ id: 16458, type: 41, manufacturer_code: 4678, write: true, min: -32768, max: 32767 }, "danfossRegulationSetpointOffset": #{ id: 16459, type: 40, manufacturer_code: 4678, write: true, min: -128, max: 127 }, "danfossAdaptionRunControl": #{ id: 16460, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossAdaptionRunStatus": #{ id: 16461, type: 24, manufacturer_code: 4678, write: true }, "danfossAdaptionRunSettings": #{ id: 16462, type: 24, manufacturer_code: 4678, write: true }, "danfossPreheatStatus": #{ id: 16463, type: 16, manufacturer_code: 4678, write: true }, "danfossPreheatTime": #{ id: 16464, type: 35, manufacturer_code: 4678, write: true }, "danfossWindowOpenFeatureEnable": #{ id: 16465, type: 16, manufacturer_code: 4678, write: true }, "danfossHeatingSystemMode": #{ id: 16473, type: 32, manufacturer_code: 4678, write: true, max: 255 }, "danfossRoomStatusCode": #{ id: 16640, type: 25, manufacturer_code: 4678, write: true }, "danfossOutputStatus": #{ id: 16656, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossRoomFloorSensorMode": #{ id: 16672, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossFloorMinSetpoint": #{ id: 16673, type: 41, manufacturer_code: 4678, write: true, min: -32768, max: 32767 }, "danfossFloorMaxSetpoint": #{ id: 16674, type: 41, manufacturer_code: 4678, write: true, min: -32768, max: 32767 }, "danfossScheduleTypeUsed": #{ id: 16688, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossIcon2PreHeat": #{ id: 16689, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossIcon2PreHeatStatus": #{ id: 16719, type: 48, manufacturer_code: 4678, write: true, max: 255 } }, #{ commands: #{ "danfossSetpointCommand": #{ id: 64, parameters: [#{ "name": "setpointType", "type": 48, "max": 255 }, #{ "name": "setpoint", "type": 41, "min": -32768, "max": 32767 }] }, "danfossPreHeatCommand": #{ id: 66, parameters: [#{ "name": "type", "type": 48, "max": 255 }, #{ "name": "timestamp", "type": 35 }] } } }),
        custom_cluster("hvacUserInterfaceCfg", 516, #{ "danfossViewingDirection": #{ id: 16384, type: 48, manufacturer_code: 4678, write: true, max: 255 } }),
        custom_cluster("haDiagnostic", 2821, #{ "danfossSystemStatusCode": #{ id: 16384, type: 25, manufacturer_code: 4678, write: true }, "danfossHeatSupplyRequest": #{ id: 16433, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossSystemStatusWater": #{ id: 16896, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossMultimasterRole": #{ id: 16897, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossIconApplication": #{ id: 16912, type: 48, manufacturer_code: 4678, write: true, max: 255 }, "danfossIconForcedHeatingCooling": #{ id: 16928, type: 48, manufacturer_code: 4678, write: true, max: 255 } }),
        // danfossThermostat: m.thermostat with its own setpoint command, running state and exposes
        extend(#{
            exposes: thermostat_exposes(),
            to_zigbee: [tz_setpoint()],
        }),
        without_exposes(thermostat(#{
            setpoints: #{ values: #{ occupiedHeatingSetpoint: #{ min: 5, max: 35, step: 0.5 } } },
            pi_heating_demand: #{ values: true, dont_map_pi_heating_demand: true },
            system_mode: #{ values: ["heat"] },
            programming_operation_mode: #{ values: ["setpoint", "schedule", "schedule_with_preheat", "eco"] },
            setpoints_limit: [["maxHeatSetpointLimit", #{ min: 5, max: 35, step: 0.5 }], ["minHeatSetpointLimit", #{ min: 5, max: 35, step: 0.5 }]],
        })),
        extend(#{
            from_zigbee: [fz_heating()],
            to_zigbee: [local::tz_read("running_state", "hvacThermostat", "danfossHeatRequired")],
            configure: [
                zcl::setup_reading("hvacThermostat", ["systemMode"]),
                zcl::setup_reading("hvacUserInterfaceCfg", ["keypadLockout"]),
                local::set_time(#{ endpoint: 1 }),
            ],
        }),
        numeric(#{ name: "abs_max_heat_setpoint_limit", cluster: "hvacThermostat", attribute: "absMaxHeatSetpointLimit", description: "Absolute Maximum Heating Setpoint Limit for the device. Adjust the 'Max heat setpoint limit' accordingly.", unit: "°C", scale: 100, entity_category: "diagnostic", access: "STATE_GET" }),
        numeric(#{ name: "abs_min_heat_setpoint_limit", cluster: "hvacThermostat", attribute: "absMinHeatSetpointLimit", description: "Absolute Minimum Heating Setpoint Limit for the device. Adjust the 'Min heat setpoint limit' accordingly.", unit: "°C", scale: 100, entity_category: "diagnostic", access: "STATE_GET" }),
        enum_lookup(#{ name: "heating_system_mode", cluster: "hvacThermostat", attribute: "danfossHeatingSystemMode", description: "Heating system type, use `boiler_heating` to improve regulation in boiler setups", lookup: [["auto_system", 0], ["boiler_heating", 1], ["default_heating", 2]], entity_category: "config", manufacturer_code: 4678 }),
        battery(),
        without_from_zigbee(enum_lookup(#{ name: "keypad_lockout", cluster: "hvacUserInterfaceCfg", attribute: "keypadLockout", description: "Enables/disables physical input on the device", lookup: [["unlock", 0], ["lock", 1]], access: "ALL", entity_category: "config" })),
        extend(#{ from_zigbee: [
            #{ cluster: "hvacUserInterfaceCfg", types: ["attributeReport", "readResponse"],
               convert: |msg, meta| if msg.data.keypadLockout != () { #{ keypad_lockout: if msg.data.keypadLockout > 0 { "lock" } else { "unlock" } } } },
        ] }),
        binary(#{ name: "mounted_mode_active", cluster: "hvacThermostat", attribute: "danfossMountedModeActive", description: "Is the unit in mounting mode. This is set to `false` for mounted (already on the radiator) or `true` for not mounted (after factory reset)", value_on: [true, 1], value_off: [false, 0], access: "STATE_GET", entity_category: "diagnostic", manufacturer_code: 4678 }),
        binary(#{ name: "mounted_mode_control", cluster: "hvacThermostat", attribute: "danfossMountedModeControl", description: "Set the unit mounting mode. `false` Go to Mounted Mode or `true` Go to Mounting Mode", value_on: [true, 1], value_off: [false, 0], access: "ALL", entity_category: "config", manufacturer_code: 4678 }),
        binary(#{ name: "thermostat_orientation", cluster: "hvacThermostat", attribute: "danfossThermostatOrientation", description: "Thermostat Orientation. This is important for the PID in how it assesses temperature.", value_on: ["vertical", 1], value_off: ["horizontal", 0], access: "ALL", entity_category: "config", manufacturer_code: 4678 }),
        binary(#{ name: "viewing_direction", cluster: "hvacUserInterfaceCfg", attribute: "danfossViewingDirection", description: "Viewing/display direction", value_on: ["upside-down", true], value_off: ["normal", false], access: "ALL", entity_category: "config", manufacturer_code: 4678 }),
        binary(#{ name: "heat_available", cluster: "hvacThermostat", attribute: "danfossHeatAvailable", description: "Not clear how this affects operation. However, it would appear that the device does not execute any motor functions if this is set to false. This may be a means to conserve battery during periods that the heating system is not energized (e.g. during summer).", value_on: [true, 1], value_off: [false, 0], access: "ALL", entity_category: "config", manufacturer_code: 4678 }),
        binary(#{ name: "heat_required", cluster: "hvacThermostat", attribute: "danfossHeatRequired", description: "Whether or not the unit needs warm water.", value_on: [true, 1], value_off: [false, 0], access: "STATE_GET", entity_category: "diagnostic", manufacturer_code: 4678 }),
        enum_lookup(#{ name: "setpoint_change_source", cluster: "hvacThermostat", attribute: "setpointChangeSource", description: "Values observed", access: "STATE", lookup: [["manual", 0], ["schedule", 1], ["externally", 2]], entity_category: "diagnostic", manufacturer_code: 4678 }),
        numeric(#{ name: "external_measured_room_sensor", cluster: "hvacThermostat", attribute: "danfossExternalMeasuredRoomSensor", description: "The temperature sensor of the TRV is — due to its design — relatively close to the heat source (i.e. the hot water in the radiator). Thus there are situations where the `local_temperature` measured by the TRV is not accurate enough: If the radiator is covered behind curtains or furniture, if the room is rather big, or if the radiator itself is big and the flow temperature is high, then the temperature in the room may easily diverge from the `local_temperature` measured by the TRV by 5°C to 8°C. In this case you might choose to use an external room sensor and send the measured value of the external room sensor to the `External_measured_room_sensor` property. The way the TRV operates on the `External_measured_room_sensor` depends on the setting of the `Radiator_covered` property: If `Radiator_covered` is `false` (Auto Offset Mode): You *must* set the `External_measured_room_sensor` property *at least* every 3 hours. After 3 hours the TRV disables this function and resets the value of the `External_measured_room_sensor` property to -8000 (disabled). You *should* set the `External_measured_room_sensor` property *at most* every 30 minutes or every 0.1°C change in measured room temperature. If `Radiator_covered` is `true` (Room Sensor Mode): You *must* set the `External_measured_room_sensor` property *at least* every 30 minutes. After 35 minutes the TRV disables this function and resets the value of the `External_measured_room_sensor` property to -8000 (disabled). You *should* set the `External_measured_room_sensor` property *at most* every 5 minutes or every 0.1°C change in measured room temperature. The unit of this value is 0.01 `°C` (so e.g. 21°C would be represented as 2100).", value_min: -8000, value_max: 3500, manufacturer_code: 4678 }),
        binary(#{ name: "radiator_covered", cluster: "hvacThermostat", attribute: "danfossRadiatorCovered", description: "Controls whether the TRV should solely rely on an external room sensor or operate in offset mode. `false` = Auto Offset Mode (use this e.g. for exposed radiators) or `true` = Room Sensor Mode (use this e.g. for covered radiators). Please note that this flag only controls how the TRV operates on the value of `External_measured_room_sensor`; only setting this flag without setting the `External_measured_room_sensor` has no (noticeable?) effect.", value_on: [true, 1], value_off: [false, 0], access: "ALL", manufacturer_code: 4678 }),
        binary(#{ name: "window_open_feature", cluster: "hvacThermostat", attribute: "danfossWindowOpenFeatureEnable", description: "Whether or not the window open feature is enabled", value_on: [true, 1], value_off: [false, 0], access: "ALL", entity_category: "config", manufacturer_code: 4678 }),
        enum_lookup(#{ name: "window_open_internal", cluster: "hvacThermostat", attribute: "danfossWindowOpenInternal", description: "0=Quarantine, 1=Windows are closed, 2=Hold - Windows are maybe about to open, 3=Open window detected, 4=In window open state from external but detected closed locally", lookup: [["quarantine", 0], ["closed", 1], ["hold", 2], ["open", 3], ["external_open", 4]], access: "STATE_GET", entity_category: "diagnostic", manufacturer_code: 4678 }),
        binary(#{ name: "window_open_external", cluster: "hvacThermostat", attribute: "danfossWindowOpenExternal", description: "Set if the window is open or closed. This setting will trigger a change in the internal window and heating demand.", value_on: [true, 1], value_off: [false, 0], access: "ALL", manufacturer_code: 4678 }),
        enum_lookup(#{ name: "day_of_week", cluster: "hvacThermostat", attribute: "danfossDayOfWeek", lookup: [["sunday", 0], ["monday", 1], ["tuesday", 2], ["wednesday", 3], ["thursday", 4], ["friday", 5], ["saturday", 6], ["away_or_vacation", 7]], description: "Exercise day of week: 0=Sun...6=Sat, 7=undefined", access: "ALL", entity_category: "config", manufacturer_code: 4678 }),
        trigger_time(),
        numeric(#{ name: "algorithm_scale_factor", cluster: "hvacThermostat", attribute: "danfossAlgorithmScaleFactor", description: "Scale factor of setpoint filter timeconstant (\"aggressiveness\" of control algorithm) 1= Quick ... 5=Moderate ... 10=Slow", value_min: 1, value_max: 10, access: "ALL", manufacturer_code: 4678 }),
        binary(#{ name: "load_balancing_enable", cluster: "hvacThermostat", attribute: "danfossLoadBalancingEnable", description: "Whether or not the thermostat acts as standalone thermostat or shares load with other thermostats in the room. The gateway must update load_room_mean if enabled.", value_on: [true, 1], value_off: [false, 0], access: "ALL", manufacturer_code: 4678 }),
        numeric(#{ name: "load_room_mean", cluster: "hvacThermostat", attribute: "danfossLoadRoomMean", description: "Mean radiator load for room calculated by gateway for load balancing purposes (-8000=undefined)", value_min: -8000, value_max: 3600, access: "ALL", manufacturer_code: 4678 }),
        numeric(#{ name: "load_estimate", cluster: "hvacThermostat", attribute: "danfossLoadEstimate", description: "Load estimate on this radiator", value_min: -8000, value_max: 3600, access: "STATE_GET", manufacturer_code: 4678 }),
        binary(#{ name: "preheat_status", cluster: "hvacThermostat", attribute: "danfossPreheatStatus", description: "Specific for pre-heat running in Zigbee Weekly Schedule mode", value_on: [true, 1], value_off: [false, 0], access: "STATE_GET", manufacturer_code: 4678 }),
        numeric(#{ name: "preheat_time", cluster: "hvacThermostat", attribute: "danfossPreheatTime", description: "Timestamp of the scheduled setpoint currently being preheated to (read-only)", access: "STATE_GET", manufacturer_code: 4678 }),
        enum_lookup(#{ name: "adaptation_run_status", cluster: "hvacThermostat", attribute: "danfossAdaptionRunStatus", description: "Status of adaptation run: None (before first run), In Progress, Valve Characteristic Found, Valve Characteristic Lost", lookup: [["none", 0], ["in_progress", 1], ["found", 2], ["lost", 4], ["lost_in_progress", 5]], access: "STATE_GET", manufacturer_code: 4678 }),
        binary(#{ name: "adaptation_run_settings", cluster: "hvacThermostat", attribute: "danfossAdaptionRunSettings", description: "Automatic adaptation run enabled (the one during the night)", value_on: [true, 1], value_off: [false, 0], access: "ALL", manufacturer_code: 4678 }),
        enum_lookup(#{ name: "adaptation_run_control", cluster: "hvacThermostat", attribute: "danfossAdaptionRunControl", description: "Adaptation run control: Initiate Adaptation Run or Cancel Adaptation Run", lookup: [["idle", 0], ["initiate_adaptation", 1], ["cancel_adaptation", 2]], access: "ALL", manufacturer_code: 4678 }),
        numeric(#{ name: "regulation_setpoint_offset", cluster: "hvacThermostat", attribute: "danfossRegulationSetpointOffset", description: "Regulation SetPoint Offset in range -2.5°C to 2.5°C in steps of 0.1°C.", value_min: -2.5, value_max: 2.5, value_step: 0.1, scale: 10, unit: "°C", access: "ALL", entity_category: "config", manufacturer_code: 4678 }),
        extend(#{ on_device_announce: [local::set_time(#{ endpoint: 1, send_policy: "queue" })] }),
        weekly_schedule(),
        extend(#{ poll: #{ interval: 60 * 60 * 24, actions: [local::set_time(#{ endpoint: 1, send_policy: "queue" })] } }),
    ],

    configure: [
        zcl::optional(zcl::bind("haDiagnostic", #{ endpoint: 1 })),
        zcl::report("haDiagnostic", "danfossSystemStatusCode", 0, 3600, 1, #{ manufacturer_code: 0x1246, endpoint: 1 }),
        zcl::read("haDiagnostic", ["danfossSystemStatusCode"], #{ manufacturer_code: 0x1246, endpoint: 1 }),
    ],
});
