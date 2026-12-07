// ShinaSystem HQM-300Z — SiHAS Zigbee Wireless Round Thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "HQM-300Z").

device(#{
    zigbee_model: ["HQM-300Z"],
    model: "HQM-300Z",
    vendor: "ShinaSystem",
    description: "SiHAS Zigbee Wireless Round Thermostat",
    ota: true,

    exposes: [
        e::climate().with_system_mode(["off", "cool", "heat"], access::ALL, "Mode of this device").with_preset(["off", "cool", "heat", "away", "schedule"], "Mode of this device (similar to system_mode)").with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_setpoint("occupied_heating_setpoint", 5, 35, 0.5, access::ALL).with_setpoint("occupied_cooling_setpoint", 5, 35, 0.5, access::ALL),
    ],

    from_zigbee: [fz::thermostat(), #{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               if msg.data.systemMode == () { return (); }
               let lookup = #{ "0": "off", "3": "cool", "4": "heat", "10": "away", "11": "schedule" };
               #{ system_mode: get_from_lookup(msg.data.systemMode, lookup), preset: get_from_lookup(msg.data.systemMode, lookup) }
           } }, #{ cluster: "msTemperatureMeasurement", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| if msg.data.measuredValue == () { () } else { #{ local_temperature: msg.data.measuredValue / 100.0 } } }],
    to_zigbee: [tz::thermostat_occupied_heating_setpoint(), tz::thermostat_occupied_cooling_setpoint(), #{ key: ["system_mode", "preset"],
           convert_set: |key, value, meta| {
               let mode = get_from_lookup(value, [["off", 0], ["cool", 3], ["heat", 4], ["away", 10], ["schedule", 11]]);
               let state = #{};
               state[key] = value;
               #{ actions: [zcl::write("hvacThermostat", "systemMode", "enum8", mode)], state: state }
           },
           convert_get: |key, meta| [zcl::read("hvacThermostat", ["systemMode"])] }, #{ key: ["local_temperature"], convert_get: |key, meta| [zcl::read("msTemperatureMeasurement", ["measuredValue"])] }],

    extend: [
        binary(#{ name: "valve_status", value_on: ["open", 1], value_off: ["close", 0], cluster: "hvacThermostat", attribute: #{ id: 36867, type: 32 }, description: "Valve status", access: "STATE_GET", reporting: #{ min: 0, max: "1_HOUR", change: 1 } }),
        numeric(#{ name: "schedule_time", cluster: "hvacThermostat", attribute: #{ id: 36866, type: 32 }, description: "Operating Time (minutes per hour). Only applicable in schedule mode.", value_min: 10, value_max: 50, value_step: 10, unit: "min", reporting: #{ min: 0, max: "1_HOUR", change: 1 } }),
        humidity(),
        battery(),
    ],

    configure: [
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedCoolingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "systemMode", 0, 600, (), #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 5, 300, 10, #{ endpoint: 1 }),
        zcl::read("hvacThermostat", ["occupiedHeatingSetpoint", "occupiedCoolingSetpoint", "systemMode"], #{ endpoint: 1 }),
    ],
});
