// Namron 540139X — Panel heater 400/600/800/1000 W
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "540139X").

// hvacThermostat attributes of Sunricher's
fn hvac_write(id, type_, value) { zcl::write("hvacThermostat", id, type_, value, #{ manufacturer_code: 0x1224 }) }
fn hvac_read(attributes) { zcl::read("hvacThermostat", attributes, #{ manufacturer_code: 0x1224 }) }

device(#{
    zigbee_model: ["5401392", "5401396", "5401393", "5401397", "5401394", "5401398", "5401395", "5401399"],
    model: "540139X",
    vendor: "Namron",
    description: "Panel heater 400/600/800/1000 W",
    ota: true,

    exposes: [
        e::power(),
        e::current(),
        e::voltage(),
        e::energy(),
        e::climate().with_setpoint("occupied_heating_setpoint", 5, 35, 0.5, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["off", "heat"], access::ALL, "Mode of this device").with_local_temperature_calibration(-3, 3, 0.1, access::ALL).with_running_state(["idle", "heat"], access::STATE_GET, "The current running state"),
        e::child_lock().with_access(access::ALL),
        e::numeric("hysterersis", access::ALL).with_unit("°C").with_description("Hysteresis setting, default: 0.5").with_value_min(0.5).with_value_max(2).with_value_step(0.1),
        e::numeric("display_brightnesss", access::ALL).with_description("Adjust brightness of display values 1(Low)-7(High)").with_value_min(1).with_value_max(7).with_value_step(1),
        e::enum_("display_auto_off", access::ALL, ["deactivated", "activated"]).with_description("Enable / Disable display auto off"),
        e::enum_("power_up_status", access::ALL, ["manual", "last_state"]).with_description("The mode after a power reset.  Default: Previous Mode. See instructions for information about manual"),
        e::binary("window_detection", access::ALL, true, false).with_description("Enables/disables window detection on the device").with_category("config"),
        e::binary("window_open", access::STATE_GET, true, false).with_description("Indicates if window is open").with_category("diagnostic"),
    ],

    from_zigbee: [
        fz::thermostat(),
        fz::metering(),
        fz::electrical_measurement(),
        // fzLocal.namron_panelheater (the branches of this model)
        #{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let data = msg.data;
               let result = #{};
               if data.operateDisplayBrightness != () { result.display_brightnesss = data.operateDisplayBrightness; }
               if data.displayAutoOff != () {
                   result.display_auto_off = get_from_lookup(data.displayAutoOff, #{ "0": "deactivated", "1": "activated" });
               }
               if data.powerUpStatus != () {
                   result.power_up_status = get_from_lookup(data.powerUpStatus, #{ "0": "manual", "1": "last_state" });
               }
               // according to real life testing 0: disable, 1: enable
               if data.windowOpenCheck2 != () { result.window_detection = data.windowOpenCheck2 == 1; }
               if data.hysterersis != () { result.hysterersis = data.hysterersis / 10.0; }
               if data.windowOpen != () { result.window_open = data.windowOpen == 1; }
               // shared with the PRO model
               if data.controlMethod != () { result.control_method = if data.controlMethod == 0 { "pid" } else { "hysteresis" }; }
               if data.adaptiveFunction != () { result.adaptive_function = data.adaptiveFunction == 0; }
               if data.pidKp != () { result.pid_kp = data.pidKp / 1000.0; }
               if data.pidKd != () { result.pid_kd = data.pidKd / 1000.0; }
               if data.pidKi != () { result.pid_ki = data.pidKi / 1000.0; }
               result
           } },
        namron::fz_hvac_user_interface(),
    ],
    to_zigbee: [
        tz::thermostat_occupied_heating_setpoint(),
        tz::thermostat_local_temperature_calibration(),
        tz::thermostat_system_mode(),
        tz::thermostat_running_state(),
        tz::thermostat_local_temperature(),
        // tzLocal.namron_panelheater: publishes nothing, the device reports the change
        #{ key: ["display_brightnesss", "display_auto_off", "power_up_status", "window_detection", "hysterersis", "window_open"],
           convert_set: |key, value, meta| switch key {
               "display_brightnesss" => [hvac_write(0x1000, "enum8", value)],
               "display_auto_off" => [hvac_write(0x1001, "enum8", get_from_lookup(value, [["deactivated", 0], ["activated", 1]]))],
               "power_up_status" => [hvac_write(0x1004, "enum8", get_from_lookup(value, [["manual", 0], ["last_state", 1]]))],
               "window_detection" => [hvac_write(0x1009, "enum8", if js_truthy(value) { 1 } else { 0 })],
               "hysterersis" => [hvac_write(0x100a, "uint8", to_number(value, "hysterersis") * 10)],
               _ => [],
           },
           convert_get: |key, meta| [hvac_read([switch key {
               "display_brightnesss" => "operateDisplayBrightness",
               "display_auto_off" => "displayAutoOff",
               "power_up_status" => "powerUpStatus",
               "window_detection" => "windowOpenCheck2",
               "hysterersis" => "hysterersis",
               "window_open" => "windowOpen",
           }])] },
        namron::tz_thermostat_child_lock(),
    ],

    extend: [
        custom_cluster("hvacThermostat", 513, #{ "operateDisplayBrightness": #{ id: 4096, type: 48, manufacturer_code: 4644, write: true }, "displayAutoOff": #{ id: 4097, type: 48, manufacturer_code: 4644, write: true }, "floorSensorType": #{ id: 4098, type: 48, manufacturer_code: 4644, write: true }, "controlType": #{ id: 4099, type: 48, manufacturer_code: 4644, write: true }, "powerUpStatus": #{ id: 4100, type: 48, manufacturer_code: 4644, write: true }, "floorSensorCalibration": #{ id: 4101, type: 40, manufacturer_code: 4644, write: true }, "dryTime": #{ id: 4102, type: 32, manufacturer_code: 4644, write: true }, "modeAfterDry": #{ id: 4103, type: 48, manufacturer_code: 4644, write: true }, "temperatureDisplay": #{ id: 4104, type: 48, manufacturer_code: 4644, write: true }, "windowOpenCheck2": #{ id: 4105, type: 32, manufacturer_code: 4644, write: true }, "hysterersis": #{ id: 4106, type: 32, manufacturer_code: 4644, write: true }, "windowOpen": #{ id: 4107, type: 48, manufacturer_code: 4644, write: true }, "adaptiveFunction": #{ id: 4108, type: 48, manufacturer_code: 4644, write: true }, "alarmAirTempOverValue": #{ id: 8193, type: 32, manufacturer_code: 4644, write: true }, "awayModeSet": #{ id: 8194, type: 48, manufacturer_code: 4644, write: true }, "pidKp": #{ id: 8198, type: 33, manufacturer_code: 4644, write: true }, "pidKd": #{ id: 8199, type: 33, manufacturer_code: 4644, write: true }, "pidKi": #{ id: 8200, type: 33, manufacturer_code: 4644, write: true }, "controlMethod": #{ id: 8201, type: 48, manufacturer_code: 4644, write: true }, "windowOpenCheck": #{ id: 32768, type: 16, write: true }, "antiFrost": #{ id: 32769, type: 16, write: true }, "windowState": #{ id: 32770, type: 16 }, "workDays": #{ id: 32771, type: 48, manufacturer_code: 4644 }, "sensorMode": #{ id: 32772, type: 48, write: true }, "displayActiveBacklight": #{ id: 32773, type: 32, manufacturer_code: 4644, write: true }, "fault": #{ id: 32774, type: 48, manufacturer_code: 4644 }, "backlightOnoff": #{ id: 32777, type: 16, manufacturer_code: 4644, write: true }, "timeSync": #{ id: 32778, type: 16, manufacturer_code: 4644, write: true }, "deviceTime": #{ id: 32779, type: 35, manufacturer_code: 4644, write: true }, "absMinHeatSetpointLimitF": #{ id: 32780, type: 41, manufacturer_code: 4644, write: true }, "absMaxHeatSetpointLimitF": #{ id: 32781, type: 41, manufacturer_code: 4644, write: true }, "absMinCoolSetpointLimitF": #{ id: 32782, type: 41, manufacturer_code: 4644, write: true }, "absMaxCoolSetpointLimitF": #{ id: 32783, type: 41, manufacturer_code: 4644, write: true }, "occupiedCoolingSetpointF": #{ id: 32784, type: 41, manufacturer_code: 4644, write: true }, "occupiedHeatingSetpointF": #{ id: 32785, type: 41, manufacturer_code: 4644, write: true }, "localTemperatureF": #{ id: 32786, type: 41, manufacturer_code: 4644, write: true }, "holidayTempSet": #{ id: 32787, type: 41, manufacturer_code: 4644, write: true }, "holidayTempSetF": #{ id: 32795, type: 41, manufacturer_code: 4644, write: true }, "regulationMode": #{ id: 32796, type: 48, manufacturer_code: 4644, write: true }, "regulatorPercentage": #{ id: 32797, type: 41, manufacturer_code: 4644, write: true }, "summerWinterSwitch": #{ id: 32798, type: 16, manufacturer_code: 4644, write: true }, "vacationMode": #{ id: 32799, type: 16, manufacturer_code: 4644, write: true }, "vacationStartDate": #{ id: 32800, type: 35, manufacturer_code: 4644, write: true }, "vacationEndDate": #{ id: 32801, type: 35, manufacturer_code: 4644, write: true }, "autoTime": #{ id: 32802, type: 16, manufacturer_code: 4644, write: true }, "boostTimeSet": #{ id: 32803, type: 48, manufacturer_code: 4644, write: true }, "boostTimeRemaining": #{ id: 32804, type: 32, manufacturer_code: 4644 }, "displayAutoOff2": #{ id: 32809, type: 48, manufacturer_code: 4644, write: true } }),
        enum_lookup(#{ name: "temperature_display_mode", cluster: "hvacUserInterfaceCfg", attribute: "tempDisplayMode", lookup: [["celsius", 0], ["fahrenheit", 1]], description: "Unit shown on the device's own screen.", reporting: false, entity_category: "config" }),
    ],

    configure: [
        reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 1 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsVoltage", 10, 3600, 20, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsCurrent", 10, 3600, 10, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "activePower", 10, 3600, 15, #{ endpoint: 1 }),
        zcl::report("seMetering", "currentSummDelivered", 300, 3600, 257, #{ endpoint: 1 }),
        reporting::thermostat_temperature(#{ endpoint: 1 }),
        reporting::thermostat_occupied_heating_setpoint(#{ endpoint: 1 }),
        reporting::thermostat_temperature(#{ endpoint: 1 }),
        reporting::thermostat_keypad_lock_mode(#{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 50, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "operateDisplayBrightness", 0, 3600, 0, #{ manufacturer_code: 0x1224, endpoint: 1 }),
        zcl::report("hvacThermostat", "displayAutoOff", 0, 3600, 0, #{ manufacturer_code: 0x1224, endpoint: 1 }),
        zcl::report("hvacThermostat", "powerUpStatus", 0, 3600, 0, #{ manufacturer_code: 0x1224, endpoint: 1 }),
        zcl::report("hvacThermostat", "windowOpenCheck2", 0, 3600, 0, #{ manufacturer_code: 0x1224, endpoint: 1 }),
        zcl::report("hvacThermostat", "hysterersis", 0, 3600, 0, #{ manufacturer_code: 0x1224, endpoint: 1 }),
        zcl::report("hvacThermostat", "windowOpen", 0, 3600, 0, #{ manufacturer_code: 0x1224, endpoint: 1 }),
        zcl::read("hvacThermostat", ["systemMode", "runningState", "occupiedHeatingSetpoint"], #{ endpoint: 1 }),
        zcl::read("hvacUserInterfaceCfg", ["keypadLockout"], #{ endpoint: 1 }),
        zcl::read("hvacThermostat", ["operateDisplayBrightness", "displayAutoOff", "powerUpStatus", "windowOpenCheck2", "hysterersis", "windowOpen"], #{ manufacturer_code: 0x1224, endpoint: 1 }),
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("genAlarms", #{ endpoint: 1 }),
        zcl::bind("genTime", #{ endpoint: 1 }),
        zcl::bind("hvacUserInterfaceCfg", #{ endpoint: 1 }),
    ],
});
