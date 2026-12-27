// Namron 4512776/4512777 — Zigbee thermostat for panel heater PRO (white 4512776 / black 4512777)
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512776/4512777").

// hvacThermostat attributes of Sunricher's
fn hvac_write(id, type_, value) { zcl::write("hvacThermostat", id, type_, value, #{ manufacturer_code: 0x1224 }) }
fn hvac_read(attributes) { zcl::read("hvacThermostat", attributes, #{ manufacturer_code: 0x1224 }) }

fn is_on(value) { value == true || js_string(value).to_upper() == "ON" }
fn clamp(value, low, high) { if value < low { low } else if value > high { high } else { value } }

// A switch written as `on` (0 or 1) when it is on, else as the other value
fn flag(key, id, on, attributes) {
    #{ key: [key],
       convert_set: |k, value, meta| {
           let enable = is_on(value);
           let state = #{};
           state[k] = enable;
           #{ actions: [hvac_write(id, "enum8", if enable { on } else { 1 - on })], state: state }
       },
       convert_get: |k, meta| [hvac_read(attributes)] }
}

// A PID coefficient from 0 to 1, in thousandths
fn pid(key, id, attribute) {
    #{ key: [key],
       convert_set: |k, value, meta| {
           let n = clamp(to_number(value, k), 0.0, 1.0);
           let state = #{};
           state[k] = n;
           #{ actions: [hvac_write(id, "uint16", math_round(n * 1000))], state: state }
       },
       convert_get: |k, meta| [hvac_read([attribute])] }
}

device(#{
    zigbee_model: ["Panel Heater"],
    model: "4512776/4512777",
    vendor: "Namron",
    description: "Zigbee thermostat for panel heater PRO (white 4512776 / black 4512777)",

    exposes: [
        e::climate().with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_setpoint("occupied_heating_setpoint", 5, 35, 0.5, access::ALL).with_local_temperature_calibration(-10, 10, 0.5, access::ALL).with_system_mode(["off", "heat", "auto"], access::ALL, "Mode of this device").with_running_state(["idle", "heat"], access::STATE_GET, "The current running state"),
        e::binary("state", access::ALL, "ON", "OFF").with_description("Virtual on/off (maps to systemMode)"),
        e::binary("frost_mode", access::ALL, true, false).with_description("Frost protection: HEAT + 7°C, restores previous mode/setpoint when disabled"),
        e::child_lock().with_access(access::ALL),
        e::numeric("hysteresis", access::ALL).with_unit("°C").with_description("Hysteresis (0.5–5.0°C) for on/off control").with_value_min(0.5).with_value_max(5).with_value_step(0.1),
        e::binary("window_open_detection", access::ALL, true, false).with_description("Window open detection"),
        e::binary("window_open", access::STATE, true, false).with_description("Whether the heater thinks window is open"),
        e::enum_("control_method", access::ALL, ["pid", "hysteresis"]).with_description("System control method (PID or hysteresis)"),
        e::binary("adaptive_function", access::ALL, true, false).with_description("Adaptive preheat function (on/off)"),
        e::numeric("pid_kp", access::ALL).with_description("PID Kp").with_value_min(0).with_value_max(1).with_value_step(0.01),
        e::numeric("pid_ki", access::ALL).with_description("PID Ki").with_value_min(0).with_value_max(1).with_value_step(0.01),
        e::numeric("pid_kd", access::ALL).with_description("PID Kd").with_value_min(0).with_value_max(1).with_value_step(0.01),
        e::numeric("display_brightness", access::STATE).with_description("Display brightness (read-only, set on the heater)").with_value_min(1).with_value_max(7).with_value_step(1),
        e::binary("display_auto_off", access::ALL, true, false).with_description("Display auto off after 30s without interaction"),
        e::power(),
    ],

    from_zigbee: [
        fz::thermostat(),
        // fzLocal.namron_panelheater (the branches of this model)
        #{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let data = msg.data;
               let result = #{};
               if data.operateDisplayBrightness != () { result.display_brightness = data.operateDisplayBrightness; }
               if data.displayAutoOff != () { result.display_auto_off = data.displayAutoOff == 1; }
               if data.powerUpStatus != () {
                   result.power_up_status = get_from_lookup(data.powerUpStatus, #{ "0": "manual", "1": "last_state" });
               }
               // 0: enabled, 1: disabled
               if data.windowOpenCheck2 != () { result.window_open_detection = data.windowOpenCheck2 == 0; }
               if data.hysterersis != () { result.hysteresis = data.hysterersis / 10.0; }
               if data.windowOpen != () { result.window_open = data.windowOpen == 1; }
               if data.controlMethod != () { result.control_method = if data.controlMethod == 0 { "pid" } else { "hysteresis" }; }
               // 0: enabled, 1: disabled
               if data.adaptiveFunction != () { result.adaptive_function = data.adaptiveFunction == 0; }
               if data.pidKp != () { result.pid_kp = data.pidKp / 1000.0; }
               if data.pidKd != () { result.pid_kd = data.pidKd / 1000.0; }
               if data.pidKi != () { result.pid_ki = data.pidKi / 1000.0; }
               result
           } },
        namron::fz_hvac_user_interface(),
        fz::electrical_measurement(),
    ],
    to_zigbee: [
        tz::thermostat_occupied_heating_setpoint(),
        tz::thermostat_local_temperature_calibration(),
        tz::thermostat_system_mode(),
        namron::tz_thermostat_child_lock(),
        // a virtual on/off, written as systemMode heat / off
        #{ key: ["state"],
           convert_set: |key, value, meta| {
               let on = js_string(value).to_upper() == "ON";
               #{ actions: [zcl::write("hvacThermostat", [["systemMode", if on { 4 } else { 0 }]])],
                  state: #{ state: if on { "ON" } else { "OFF" } } }
           },
           convert_get: |key, meta| [zcl::read("hvacThermostat", ["systemMode"])] },
        // heat + 7 °C, then back to the mode and setpoint before. herdsman keeps those in the
        // device's state (`_prev_*`) and deletes them afterwards; here they become null.
        #{ key: ["frost_mode"],
           convert_set: |key, value, meta| {
               let state = #{ frost_mode: is_on(value) };
               let previous = meta.state;
               let mode = 4;
               let setpoint = 700;
               if state.frost_mode {
                   for k in ["system_mode", "occupied_heating_setpoint"] {
                       if previous[`_prev_${k}`] == () && previous[k] != () { state[`_prev_${k}`] = previous[k]; }
                   }
               } else {
                   let sm = previous._prev_system_mode;
                   if is_number(sm) { mode = sm; }
                   else { mode = switch sm { "off" => 0, "auto" => 1, _ => 4 }; }
                   setpoint = previous._prev_occupied_heating_setpoint ?? 2100;
                   if is_number(setpoint) && setpoint < 100 { setpoint = math_round(setpoint * 100); }
                   for k in ["_prev_system_mode", "_prev_occupied_heating_setpoint"] {
                       if previous[k] != () { state[k] = (); }
                   }
               }
               #{ actions: [zcl::write("hvacThermostat", [["systemMode", mode], ["occupiedHeatingSetpoint", setpoint]])],
                  state: state }
           } },
        #{ key: ["hysteresis"],
           convert_set: |key, value, meta| {
               let n = clamp(to_number(value, "hysteresis"), 0.5, 5.0);
               #{ actions: [hvac_write(0x100a, "uint8", math_round(n * 10))], state: #{ hysteresis: n } }
           },
           convert_get: |key, meta| [hvac_read(["hysterersis"])] },
        flag("window_open_detection", 0x1009, 0, ["windowOpenCheck2", "windowOpen"]),
        flag("display_auto_off", 0x1001, 1, ["displayAutoOff"]),
        #{ key: ["control_method"],
           convert_set: |key, value, meta| {
               let raw = switch js_string(value).to_lower() { "pid" | "0" => 0, "hysteresis" | "1" => 1 };
               if raw == () { return []; }
               #{ actions: [hvac_write(0x2009, "enum8", raw)], state: #{ control_method: if raw == 0 { "pid" } else { "hysteresis" } } }
           },
           convert_get: |key, meta| [hvac_read(["controlMethod"])] },
        flag("adaptive_function", 0x100c, 0, ["adaptiveFunction"]),
        pid("pid_kp", 0x2006, "pidKp"),
        pid("pid_ki", 0x2008, "pidKi"),
        pid("pid_kd", 0x2007, "pidKd"),
    ],

    extend: [
        custom_cluster("hvacThermostat", 513, #{ "operateDisplayBrightness": #{ id: 4096, type: 48, manufacturer_code: 4644, write: true }, "displayAutoOff": #{ id: 4097, type: 48, manufacturer_code: 4644, write: true }, "floorSensorType": #{ id: 4098, type: 48, manufacturer_code: 4644, write: true }, "controlType": #{ id: 4099, type: 48, manufacturer_code: 4644, write: true }, "powerUpStatus": #{ id: 4100, type: 48, manufacturer_code: 4644, write: true }, "floorSensorCalibration": #{ id: 4101, type: 40, manufacturer_code: 4644, write: true }, "dryTime": #{ id: 4102, type: 32, manufacturer_code: 4644, write: true }, "modeAfterDry": #{ id: 4103, type: 48, manufacturer_code: 4644, write: true }, "temperatureDisplay": #{ id: 4104, type: 48, manufacturer_code: 4644, write: true }, "windowOpenCheck2": #{ id: 4105, type: 32, manufacturer_code: 4644, write: true }, "hysterersis": #{ id: 4106, type: 32, manufacturer_code: 4644, write: true }, "windowOpen": #{ id: 4107, type: 48, manufacturer_code: 4644, write: true }, "adaptiveFunction": #{ id: 4108, type: 48, manufacturer_code: 4644, write: true }, "alarmAirTempOverValue": #{ id: 8193, type: 32, manufacturer_code: 4644, write: true }, "awayModeSet": #{ id: 8194, type: 48, manufacturer_code: 4644, write: true }, "pidKp": #{ id: 8198, type: 33, manufacturer_code: 4644, write: true }, "pidKd": #{ id: 8199, type: 33, manufacturer_code: 4644, write: true }, "pidKi": #{ id: 8200, type: 33, manufacturer_code: 4644, write: true }, "controlMethod": #{ id: 8201, type: 48, manufacturer_code: 4644, write: true }, "windowOpenCheck": #{ id: 32768, type: 16, write: true }, "antiFrost": #{ id: 32769, type: 16, write: true }, "windowState": #{ id: 32770, type: 16 }, "workDays": #{ id: 32771, type: 48, manufacturer_code: 4644 }, "sensorMode": #{ id: 32772, type: 48, write: true }, "displayActiveBacklight": #{ id: 32773, type: 32, manufacturer_code: 4644, write: true }, "fault": #{ id: 32774, type: 48, manufacturer_code: 4644 }, "backlightOnoff": #{ id: 32777, type: 16, manufacturer_code: 4644, write: true }, "timeSync": #{ id: 32778, type: 16, manufacturer_code: 4644, write: true }, "deviceTime": #{ id: 32779, type: 35, manufacturer_code: 4644, write: true }, "absMinHeatSetpointLimitF": #{ id: 32780, type: 41, manufacturer_code: 4644, write: true }, "absMaxHeatSetpointLimitF": #{ id: 32781, type: 41, manufacturer_code: 4644, write: true }, "absMinCoolSetpointLimitF": #{ id: 32782, type: 41, manufacturer_code: 4644, write: true }, "absMaxCoolSetpointLimitF": #{ id: 32783, type: 41, manufacturer_code: 4644, write: true }, "occupiedCoolingSetpointF": #{ id: 32784, type: 41, manufacturer_code: 4644, write: true }, "occupiedHeatingSetpointF": #{ id: 32785, type: 41, manufacturer_code: 4644, write: true }, "localTemperatureF": #{ id: 32786, type: 41, manufacturer_code: 4644, write: true }, "holidayTempSet": #{ id: 32787, type: 41, manufacturer_code: 4644, write: true }, "holidayTempSetF": #{ id: 32795, type: 41, manufacturer_code: 4644, write: true }, "regulationMode": #{ id: 32796, type: 48, manufacturer_code: 4644, write: true }, "regulatorPercentage": #{ id: 32797, type: 41, manufacturer_code: 4644, write: true }, "summerWinterSwitch": #{ id: 32798, type: 16, manufacturer_code: 4644, write: true }, "vacationMode": #{ id: 32799, type: 16, manufacturer_code: 4644, write: true }, "vacationStartDate": #{ id: 32800, type: 35, manufacturer_code: 4644, write: true }, "vacationEndDate": #{ id: 32801, type: 35, manufacturer_code: 4644, write: true }, "autoTime": #{ id: 32802, type: 16, manufacturer_code: 4644, write: true }, "boostTimeSet": #{ id: 32803, type: 48, manufacturer_code: 4644, write: true }, "boostTimeRemaining": #{ id: 32804, type: 32, manufacturer_code: 4644 }, "displayAutoOff2": #{ id: 32809, type: 48, manufacturer_code: 4644, write: true } }),
        electricity_meter(#{ cluster: "both", energy: #{ divisor: 10 }, power: false, voltage: false, current: false, configure_reporting: false }),
    ],

    configure: [
        zcl::save_attributes("seMetering", #{ divisor: 10, multiplier: 1 }, #{ endpoint: 1 }),
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("hvacUserInterfaceCfg", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 50, #{ endpoint: 1 }),
        reporting::thermostat_occupied_heating_setpoint(#{ endpoint: 1 }),
        zcl::read("hvacThermostat", ["localTemp", "occupiedHeatingSetpoint", "systemMode"], #{ endpoint: 1 }),
        zcl::optional(zcl::read("hvacThermostat", ["operateDisplayBrightness", "displayAutoOff", "windowOpenCheck2", "hysterersis", "windowOpen", "adaptiveFunction", "pidKp", "pidKd", "pidKi", "controlMethod"], #{ manufacturer_code: 0x1224, endpoint: 1 })),
        zcl::optional(zcl::read("hvacUserInterfaceCfg", ["keypadLockout"], #{ endpoint: 1 })),
        zcl::optional(zcl::read("haElectricalMeasurement", ["activePower"], #{ endpoint: 1 })),
        zcl::optional(zcl::read("seMetering", ["currentSummDelivered"], #{ endpoint: 1 })),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
