// Acova ALCANTARA2 — Alcantara 2 heater
// Port of the zigbee-herdsman-converters definition (src/devices/acova.ts, "ALCANTARA2").

device(#{
    zigbee_model: ["ALCANTARA2 D1.00P1.01Z1.00\u0000\u0000\u0000\u0000\u0000\u0000", "ALCANTARA2 D1.00P1.02Z1.00\u0000\u0000\u0000\u0000\u0000\u0000"],
    model: "ALCANTARA2",
    vendor: "Acova",
    description: "Alcantara 2 heater",

    exposes: [
        e::climate().with_setpoint("occupied_heating_setpoint", 7, 28, 0.5, access::ALL).with_setpoint("unoccupied_heating_setpoint", 7, 28, 0.5, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["off", "heat", "auto"], access::ALL, "Mode of this device").with_running_state(["idle", "heat"], access::STATE_GET, "The current running state"),
    ],

    from_zigbee: [#{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| { let result = fz::thermostat().convert(msg, meta); if result != () && msg.data.systemMode != () { result.system_mode = get_from_lookup(msg.data.systemMode, [["0", "off"], ["1", "heat"], ["3", "auto"], ["4", "away_or_vacation"]]); } if meta.model == "ALCANTARA2" { result.local_temperature = (); } result } }, fz::hvac_user_interface()],
    to_zigbee: [tz::thermostat_local_temperature(), #{ key: ["system_mode"], convert_set: |key, value, meta| { let mode = switch value { "off" => 0, "heat" => 1, "auto" => 3, "away_or_vacation" => 4 }; if mode == () { mode = switch value { "off" => 0, "auto" => 1, "cool" => 3, "heat" => 4, "emergency heating" => 5, "precooling" => 6, "fan_only" => 7, "dry" => 8, "Sleep" => 9, _ => value }; } #{ actions: [zcl::write("hvacThermostat", "systemMode", "enum8", mode)], state: #{ system_mode: value } } }, convert_get: |key, meta| [zcl::read("hvacThermostat", ["systemMode"])] }, tz::thermostat_occupied_heating_setpoint(), tz::thermostat_unoccupied_heating_setpoint(), tz::thermostat_running_state()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "runningState", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "unoccupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
    ],
});
