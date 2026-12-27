// Namron 4512758 — Zigbee thermostat 16A
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512758").

device(#{
    zigbee_model: ["4512758", "4512759"],
    model: "4512758",
    vendor: "Namron",
    description: "Zigbee thermostat 16A",
    white_label: [
        #{ vendor: "Namron", model: "4512759", fingerprint: [#{ model_id: "4512759" }] },
    ],

    exposes: [
        e::climate().with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_setpoint("occupied_heating_setpoint", 0, 40, 0.5, access::ALL).with_local_temperature_calibration(-10, 10, 1, access::ALL).with_system_mode(["off", "heat"], access::ALL, "Mode of this device").with_running_state(["idle", "cool", "heat"], access::STATE_GET, "The current running state"),
        e::child_lock().with_access(access::ALL),
    ],

    from_zigbee: [
        // fzLocal.namron_thermostat2: the running *mode* as the running state (idle's 0x10 isn't a mode)
        #{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"],
           options: [e::binary("local_temperature_based_on_sensor", access::SET, true, false).with_label("Local temperature sensor reporting").with_description("Base local temperature on sensor choice (default false).")],
           convert: |msg, meta| {
               if msg.data.runningMode == 0x10 { msg.data.runningMode = 0; }
               if msg.data.runningMode != () {
                   msg.data.runningState = switch msg.data.runningMode { 0 => 0, 3 => 2, 4 => 5 };
               }
               fz::thermostat(#{ dont_map_pi_heating_demand: true }).convert(msg, meta)
           } },
        fz::metering(),
        fz::electrical_measurement(),
        namron::fz_hvac_user_interface(),
    ],
    to_zigbee: [
        #{ key: ["running_state"], convert_get: |key, meta| [zcl::read("hvacThermostat", ["runningMode"])] },
        tz::thermostat_local_temperature(),
        tz::thermostat_min_heat_setpoint_limit(),
        tz::thermostat_max_heat_setpoint_limit(),
        tz::thermostat_local_temperature_calibration(),
        tz::thermostat_occupied_heating_setpoint(),
        tz::thermostat_control_sequence_of_operation(),
        tz::thermostat_system_mode(),
        tz::thermostat_running_mode(),
        namron::tz_thermostat_child_lock(),
    ],

    extend: [
        custom_cluster("hvacThermostat", 513, #{ "operateDisplayBrightness": #{ id: 4096, type: 48, manufacturer_code: 4644, write: true }, "displayAutoOff": #{ id: 4097, type: 48, manufacturer_code: 4644, write: true }, "floorSensorType": #{ id: 4098, type: 48, manufacturer_code: 4644, write: true }, "controlType": #{ id: 4099, type: 48, manufacturer_code: 4644, write: true }, "powerUpStatus": #{ id: 4100, type: 48, manufacturer_code: 4644, write: true }, "floorSensorCalibration": #{ id: 4101, type: 40, manufacturer_code: 4644, write: true }, "dryTime": #{ id: 4102, type: 32, manufacturer_code: 4644, write: true }, "modeAfterDry": #{ id: 4103, type: 48, manufacturer_code: 4644, write: true }, "temperatureDisplay": #{ id: 4104, type: 48, manufacturer_code: 4644, write: true }, "windowOpenCheck2": #{ id: 4105, type: 32, manufacturer_code: 4644, write: true }, "hysterersis": #{ id: 4106, type: 32, manufacturer_code: 4644, write: true }, "windowOpen": #{ id: 4107, type: 48, manufacturer_code: 4644, write: true }, "adaptiveFunction": #{ id: 4108, type: 48, manufacturer_code: 4644, write: true }, "alarmAirTempOverValue": #{ id: 8193, type: 32, manufacturer_code: 4644, write: true }, "awayModeSet": #{ id: 8194, type: 48, manufacturer_code: 4644, write: true }, "pidKp": #{ id: 8198, type: 33, manufacturer_code: 4644, write: true }, "pidKd": #{ id: 8199, type: 33, manufacturer_code: 4644, write: true }, "pidKi": #{ id: 8200, type: 33, manufacturer_code: 4644, write: true }, "controlMethod": #{ id: 8201, type: 48, manufacturer_code: 4644, write: true }, "windowOpenCheck": #{ id: 32768, type: 16, write: true }, "antiFrost": #{ id: 32769, type: 16, write: true }, "windowState": #{ id: 32770, type: 16 }, "workDays": #{ id: 32771, type: 48, manufacturer_code: 4644 }, "sensorMode": #{ id: 32772, type: 48, write: true }, "displayActiveBacklight": #{ id: 32773, type: 32, manufacturer_code: 4644, write: true }, "fault": #{ id: 32774, type: 48, manufacturer_code: 4644 }, "backlightOnoff": #{ id: 32777, type: 16, manufacturer_code: 4644, write: true }, "timeSync": #{ id: 32778, type: 16, manufacturer_code: 4644, write: true }, "deviceTime": #{ id: 32779, type: 35, manufacturer_code: 4644, write: true }, "absMinHeatSetpointLimitF": #{ id: 32780, type: 41, manufacturer_code: 4644, write: true }, "absMaxHeatSetpointLimitF": #{ id: 32781, type: 41, manufacturer_code: 4644, write: true }, "absMinCoolSetpointLimitF": #{ id: 32782, type: 41, manufacturer_code: 4644, write: true }, "absMaxCoolSetpointLimitF": #{ id: 32783, type: 41, manufacturer_code: 4644, write: true }, "occupiedCoolingSetpointF": #{ id: 32784, type: 41, manufacturer_code: 4644, write: true }, "occupiedHeatingSetpointF": #{ id: 32785, type: 41, manufacturer_code: 4644, write: true }, "localTemperatureF": #{ id: 32786, type: 41, manufacturer_code: 4644, write: true }, "holidayTempSet": #{ id: 32787, type: 41, manufacturer_code: 4644, write: true }, "holidayTempSetF": #{ id: 32795, type: 41, manufacturer_code: 4644, write: true }, "regulationMode": #{ id: 32796, type: 48, manufacturer_code: 4644, write: true }, "regulatorPercentage": #{ id: 32797, type: 41, manufacturer_code: 4644, write: true }, "summerWinterSwitch": #{ id: 32798, type: 16, manufacturer_code: 4644, write: true }, "vacationMode": #{ id: 32799, type: 16, manufacturer_code: 4644, write: true }, "vacationStartDate": #{ id: 32800, type: 35, manufacturer_code: 4644, write: true }, "vacationEndDate": #{ id: 32801, type: 35, manufacturer_code: 4644, write: true }, "autoTime": #{ id: 32802, type: 16, manufacturer_code: 4644, write: true }, "boostTimeSet": #{ id: 32803, type: 48, manufacturer_code: 4644, write: true }, "boostTimeRemaining": #{ id: 32804, type: 32, manufacturer_code: 4644 }, "displayAutoOff2": #{ id: 32809, type: 48, manufacturer_code: 4644, write: true } }),
        on_off(#{ power_on_behavior: false }),
        electricity_meter(#{ voltage: false }),
        binary(#{ name: "away_mode", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "hvacThermostat", attribute: "antiFrost", description: "Enable or Disable Away/Anti-freeze mode" }),
        binary(#{ name: "window_open_check", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "hvacThermostat", attribute: "windowOpenCheck", description: "Enable or Disable open window detection", entity_category: "config" }),
        binary(#{ name: "window_open", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "hvacThermostat", attribute: "windowState", description: "On if window is currently detected as open", access: "STATE_GET" }),
        numeric(#{ name: "backlight_level", unit: "%", value_min: 0, value_max: 100, value_step: 10, cluster: "hvacThermostat", attribute: #{ id: 32773, type: 32 }, description: "Brightness of the display", entity_category: "config" }),
        binary(#{ name: "backlight_onoff", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "hvacThermostat", attribute: #{ id: 32777, type: 16 }, description: "Enable or Disable display light", entity_category: "config" }),
        enum_lookup(#{ name: "sensor_mode", lookup: [["air", 0], ["floor", 1], ["both", 2], ["percent", 6]], cluster: "hvacThermostat", attribute: "sensorMode", description: "Select which sensor the thermostat uses to control the room. In 'percent' mode the temperature is not used for control: the relay is on for pi_heating_demand % of every regulator_cycle.", entity_category: "config" }),
        numeric(#{ name: "pi_heating_demand", unit: "%", value_min: 0, value_max: 100, value_step: 1, cluster: "hvacThermostat", attribute: #{ id: 8, type: 32 }, description: "Heating demand in %. In 'percent' sensor mode this sets the share of each regulator cycle the relay is on; in the other modes it reports the thermostat's own demand." }),
        numeric(#{ name: "regulator_cycle", unit: "min", value_min: 1, value_max: 30, value_step: 1, cluster: "hvacThermostat", attribute: #{ id: 32775, type: 32 }, description: "Length of one on/off cycle in 'percent' sensor mode.", entity_category: "config" }),
    ],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("genAlarms", #{ endpoint: 1 }),
        zcl::bind("hvacUserInterfaceCfg", #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 50, #{ endpoint: 1 }),
        reporting::thermostat_occupied_heating_setpoint(#{ endpoint: 1 }),
        reporting::thermostat_keypad_lock_mode(#{ endpoint: 1 }),
        zcl::read("hvacThermostat", ["systemMode", "runningMode", "occupiedHeatingSetpoint"], #{ endpoint: 1 }),
        zcl::read("hvacThermostat", ["windowOpenCheck", "antiFrost", "windowState", "sensorMode"], #{ endpoint: 1 }),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
