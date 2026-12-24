// Sunricher SR-ZG9095B — Touch thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts).


// fzLocal.ZG9095B
fn fz_min_setpoint_deadband() {
    #{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
        let result = #{};
        let value = msg.data.minSetpointDeadBand;
        if value != () {
            result[postfix_with_endpoint_name("min_setpoint_deadband", msg, meta)] = precision_round(value, 2) / 10.0;
        }
        result
    } }
}

// tzLocal.ZG9095B.temperature_display / sensor / lcd_brightness: an enum8 of Sunricher's (the
// lookup as pairs, so an unknown value's error lists the names in herdsman's order)
fn tz_manufacturer_enum(key, attribute, lookup) {
    #{ key: [key],
       convert_set: |key, value, meta| {
           let action = zcl::write("hvacThermostat", attribute, "enum8", get_from_lookup(value, lookup), #{ manufacturer_code: 0x1224 });
           let state = #{};
           state[key] = value;
           #{ actions: [action], state: state }
       },
       convert_get: |key, meta| [zcl::read("hvacThermostat", [attribute], #{ manufacturer_code: 0x1224 })] }
}

// tzLocal.ZG9095B.min_setpoint_deadband
fn tz_min_setpoint_deadband() {
    #{ key: ["min_setpoint_deadband"],
       convert_set: |key, value, meta| #{
           actions: [zcl::write("hvacThermostat", [["minSetpointDeadBand", math_round(js_number(value) * 10)]])],
           state: #{ min_setpoint_deadband: value } },
       convert_get: |key, meta| [zcl::read("hvacThermostat", ["minSetpointDeadBand"])] }
}

device(#{
    zigbee_model: ["ZG9095B"],
    model: "SR-ZG9095B",
    vendor: "Sunricher",
    description: "Touch thermostat",

    exposes: [
        e::numeric("outdoor_temperature", access::STATE_GET).with_unit("°C").with_description("Current temperature measured from the floor sensor"),
        e::climate().with_setpoint("occupied_heating_setpoint", 5, 32, 0.1, access::ALL).with_setpoint("unoccupied_heating_setpoint", 5, 32, 0.1, access::ALL).with_setpoint("occupied_cooling_setpoint", 5, 32, 0.1, access::ALL).with_setpoint("unoccupied_cooling_setpoint", 5, 32, 0.1, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_local_temperature_calibration(-2.5, 2.5, 0.1, access::ALL).with_system_mode(["off", "auto", "cool", "heat", "fan_only"], access::ALL, "Mode of this device").with_running_state(["idle", "heat", "cool", "fan_only"], access::STATE_GET, "The current running state").with_fan_mode(["off", "low", "medium", "high", "auto"], access::ALL, "Mode of the fan").with_control_sequence_of_operation(["cooling_only", "heating_only", "cooling_and_heating_4-pipes"], access::STATE, "Operating environment of the thermostat"),
        e::binary("away_mode", access::ALL, "ON", "OFF").with_description("Enable/disable away mode"),
        e::binary("child_lock", access::ALL, "UNLOCK", "LOCK").with_description("Enables/disables physical input on the device"),
        e::enum_("lcd_brightness", access::ALL, ["low", "mid", "high"]).with_description("OLED brightness when operating the buttons.  Default: Medium."),
        e::enum_("button_vibration_level", access::ALL, ["off", "low", "high"]).with_description("Key beep volume and vibration level.  Default: Low."),
        e::enum_("floor_sensor_type", access::ALL, ["10k", "15k", "50k", "100k", "12k"]).with_description("Type of the external floor sensor.  Default: NTC 10K/25."),
        e::enum_("sensor", access::ALL, ["room", "floor"]).with_description("The sensor used for heat control.  Default: Room Sensor."),
        e::enum_("powerup_status", access::ALL, ["default", "last_status"]).with_description("The mode after a power reset.  Default: Previous Mode."),
        e::numeric("floor_sensor_calibration", access::ALL).with_unit("°C").with_description("The tempearatue calibration for the external floor sensor, between -3 and 3 in 0.1°C.  Default: 0.").with_value_min(-2.5).with_value_max(2.5).with_value_step(0.1),
        e::enum_("temperature_display", access::ALL, ["room", "set", "floor"]).with_description("The temperature on the display. room: shows the temperature recorded by the sensor embedded in the thermostat. set: shows the set (target) temperature. floor: shows the temperature recorded by the external floor sensor  Default: Room Temperature."),
        e::numeric("min_setpoint_deadband", access::ALL).with_unit("°C").with_description("This parameter refers to the minimum difference between cooling and heating temperatures. between 1 and 1.5 in 0.1 °C  Default: 1 °C. The hysteresis used by this device = MinSetpointDeadBand /2").with_value_min(1).with_value_max(1.5).with_value_step(0.1),
    ],

    from_zigbee: [
        fz::thermostat(),
        namron::fz_thermostat(),
        fz::metering(),
        fz::electrical_measurement(),
        namron::fz_hvac_user_interface(),
        fz_min_setpoint_deadband(),
        fz::fan(),
    ],
    to_zigbee: [
        tz_manufacturer_enum("temperature_display", 0x1008, [["room", 0], ["set", 1], ["floor", 2]]),
        tz_manufacturer_enum("sensor", 0x1003, [["room", 1], ["floor", 2]]),
        tz_manufacturer_enum("lcd_brightness", 0x1000, [["low", 1], ["mid", 2], ["high", 3]]),
        tz::thermostat_occupied_heating_setpoint(),
        tz::thermostat_unoccupied_heating_setpoint(),
        tz::thermostat_occupied_cooling_setpoint(),
        tz::thermostat_unoccupied_cooling_setpoint(),
        tz::thermostat_local_temperature_calibration(),
        tz::thermostat_local_temperature(),
        tz::thermostat_outdoor_temperature(),
        tz::thermostat_system_mode(),
        tz::thermostat_control_sequence_of_operation(),
        tz::thermostat_running_state(),
        namron::tz_thermostat(),
        namron::tz_thermostat_child_lock(),
        tz::fan_mode(),
        tz_min_setpoint_deadband(),
    ],

    extend: [
        custom_cluster("hvacThermostat", 513, #{ "operateDisplayBrightness": #{ id: 4096, type: 48, manufacturer_code: 4644, write: true }, "displayAutoOff": #{ id: 4097, type: 48, manufacturer_code: 4644, write: true }, "floorSensorType": #{ id: 4098, type: 48, manufacturer_code: 4644, write: true }, "controlType": #{ id: 4099, type: 48, manufacturer_code: 4644, write: true }, "powerUpStatus": #{ id: 4100, type: 48, manufacturer_code: 4644, write: true }, "floorSensorCalibration": #{ id: 4101, type: 40, manufacturer_code: 4644, write: true }, "dryTime": #{ id: 4102, type: 32, manufacturer_code: 4644, write: true }, "modeAfterDry": #{ id: 4103, type: 48, manufacturer_code: 4644, write: true }, "temperatureDisplay": #{ id: 4104, type: 48, manufacturer_code: 4644, write: true }, "windowOpenCheck2": #{ id: 4105, type: 32, manufacturer_code: 4644, write: true }, "hysterersis": #{ id: 4106, type: 32, manufacturer_code: 4644, write: true }, "windowOpen": #{ id: 4107, type: 48, manufacturer_code: 4644, write: true }, "adaptiveFunction": #{ id: 4108, type: 48, manufacturer_code: 4644, write: true }, "alarmAirTempOverValue": #{ id: 8193, type: 32, manufacturer_code: 4644, write: true }, "awayModeSet": #{ id: 8194, type: 48, manufacturer_code: 4644, write: true }, "pidKp": #{ id: 8198, type: 33, manufacturer_code: 4644, write: true }, "pidKd": #{ id: 8199, type: 33, manufacturer_code: 4644, write: true }, "pidKi": #{ id: 8200, type: 33, manufacturer_code: 4644, write: true }, "controlMethod": #{ id: 8201, type: 48, manufacturer_code: 4644, write: true }, "windowOpenCheck": #{ id: 32768, type: 16, write: true }, "antiFrost": #{ id: 32769, type: 16, write: true }, "windowState": #{ id: 32770, type: 16 }, "workDays": #{ id: 32771, type: 48, manufacturer_code: 4644 }, "sensorMode": #{ id: 32772, type: 48, write: true }, "displayActiveBacklight": #{ id: 32773, type: 32, manufacturer_code: 4644, write: true }, "fault": #{ id: 32774, type: 48, manufacturer_code: 4644 }, "backlightOnoff": #{ id: 32777, type: 16, manufacturer_code: 4644, write: true }, "timeSync": #{ id: 32778, type: 16, manufacturer_code: 4644, write: true }, "deviceTime": #{ id: 32779, type: 35, manufacturer_code: 4644, write: true }, "absMinHeatSetpointLimitF": #{ id: 32780, type: 41, manufacturer_code: 4644, write: true }, "absMaxHeatSetpointLimitF": #{ id: 32781, type: 41, manufacturer_code: 4644, write: true }, "absMinCoolSetpointLimitF": #{ id: 32782, type: 41, manufacturer_code: 4644, write: true }, "absMaxCoolSetpointLimitF": #{ id: 32783, type: 41, manufacturer_code: 4644, write: true }, "occupiedCoolingSetpointF": #{ id: 32784, type: 41, manufacturer_code: 4644, write: true }, "occupiedHeatingSetpointF": #{ id: 32785, type: 41, manufacturer_code: 4644, write: true }, "localTemperatureF": #{ id: 32786, type: 41, manufacturer_code: 4644, write: true }, "holidayTempSet": #{ id: 32787, type: 41, manufacturer_code: 4644, write: true }, "holidayTempSetF": #{ id: 32795, type: 41, manufacturer_code: 4644, write: true }, "regulationMode": #{ id: 32796, type: 48, manufacturer_code: 4644, write: true }, "regulatorPercentage": #{ id: 32797, type: 41, manufacturer_code: 4644, write: true }, "summerWinterSwitch": #{ id: 32798, type: 16, manufacturer_code: 4644, write: true }, "vacationMode": #{ id: 32799, type: 16, manufacturer_code: 4644, write: true }, "vacationStartDate": #{ id: 32800, type: 35, manufacturer_code: 4644, write: true }, "vacationEndDate": #{ id: 32801, type: 35, manufacturer_code: 4644, write: true }, "autoTime": #{ id: 32802, type: 16, manufacturer_code: 4644, write: true }, "boostTimeSet": #{ id: 32803, type: 48, manufacturer_code: 4644, write: true }, "boostTimeRemaining": #{ id: 32804, type: 32, manufacturer_code: 4644 }, "displayAutoOff2": #{ id: 32809, type: 48, manufacturer_code: 4644, write: true } }),
    ],
    poll: [#{ interval: 86400, actions: [zcl::write_local_time(1)] }],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::bind("genTime", #{ endpoint: 1 }),
        zcl::bind("hvacUserInterfaceCfg", #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "unoccupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::optional(zcl::report("hvacUserInterfaceCfg", "keypadLockout", 10, 3600, (), #{ endpoint: 1 })),
        zcl::report("hvacThermostat", #{ id: 0x1000, type: "enum8" }, 0, 3600, 0, #{ manufacturer_code: 0x1224, endpoint: 1 }),
        zcl::report("hvacThermostat", #{ id: 0x1001, type: "enum8" }, 0, 3600, 0, #{ manufacturer_code: 0x1224, endpoint: 1 }),
        zcl::report("hvacThermostat", #{ id: 0x1002, type: "enum8" }, 0, 3600, 0, #{ manufacturer_code: 0x1224, endpoint: 1 }),
        zcl::report("hvacThermostat", #{ id: 0x1003, type: "enum8" }, 0, 3600, 0, #{ manufacturer_code: 0x1224, endpoint: 1 }),
        zcl::report("hvacThermostat", #{ id: 0x1004, type: "enum8" }, 0, 3600, 0, #{ manufacturer_code: 0x1224, endpoint: 1 }),
        zcl::report("hvacThermostat", #{ id: 0x1005, type: "int8" }, 0, 3600, 0, #{ manufacturer_code: 0x1224, endpoint: 1 }),
        zcl::report("hvacThermostat", #{ id: 0x1006, type: "uint8" }, 0, 3600, 0, #{ manufacturer_code: 0x1224, endpoint: 1 }),
        zcl::report("hvacThermostat", #{ id: 0x1008, type: "enum8" }, 0, 3600, 0, #{ manufacturer_code: 0x1224, endpoint: 1 }),
        zcl::report("hvacThermostat", #{ id: 0x2002, type: "enum8" }, 0, 3600, 0, #{ manufacturer_code: 0x1224, endpoint: 1 }),
        zcl::report("hvacThermostat", #{ id: 0x001b, type: "enum8" }, 0, 3600, 0, #{ endpoint: 1 }),
        // syncTime(endpoint): its failure is only logged (herdsman logs `String(e)`, the exposes
        // presets, not the error)
        zcl::optional(zcl::write_local_time("genTime", "time", "utc", #{ endpoint: 1 })),
        zcl::read("hvacThermostat", ["systemMode", "runningState", "occupiedHeatingSetpoint"], #{ endpoint: 1 }),
        zcl::read("hvacThermostat", [0x001b], #{ endpoint: 1 }),
        zcl::read("hvacThermostat", [0x1000, 0x1001, 0x1002, 0x1003, 0x2002], #{ manufacturer_code: 0x1224, endpoint: 1 }),
        zcl::read("hvacThermostat", [0x1004, 0x1005, 0x1006], #{ manufacturer_code: 0x1224, endpoint: 1 }),
        zcl::read("hvacThermostat", [0x1008], #{ manufacturer_code: 0x1224, endpoint: 1 }),
    ],
});
