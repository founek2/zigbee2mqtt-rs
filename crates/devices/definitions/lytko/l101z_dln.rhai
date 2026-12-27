// Lytko L101Z-DLN — Dual channel Zigbee thermostat without screen
// Port of the zigbee-herdsman-converters definition (src/devices/lytko.ts, "L101Z-DLN").

import "local";

device(#{
    zigbee_model: ["L101Z-DLN"],
    model: "L101Z-DLN",
    vendor: "Lytko",
    description: "Dual channel Zigbee thermostat without screen",
    ota: true,
    endpoints: #{ l4: 4, l3: 3, l1: 1 },
    multi_endpoint: true,

    exposes: [
        e::climate().with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_setpoint("occupied_heating_setpoint", 15, 35, 0.5, access::ALL).with_system_mode(["off", "heat"], access::ALL, "Mode of this device").with_running_mode(["off", "heat"], access::STATE_GET, "The current running mode").with_local_temperature_calibration(-3, 3, 0.1, access::ALL).with_endpoint("l3"),
        e::numeric("min_setpoint_deadband", access::ALL).with_unit("C").with_description("Hysteresis setting").with_value_min(0).with_value_max(3).with_value_step(0.1).with_endpoint("l3"),
        e::enum_("sensor_type", access::ALL, ["3.3", "5", "6.8", "10", "12", "14.8", "15", "20", "33", "47"]).with_description("Type of sensor. Sensor resistance value (kOhm)").with_endpoint("l3"),
        e::binary("target_temp_first", access::ALL, true, false).with_description("Display current temperature or target temperature").with_endpoint("l3"),
        e::climate().with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_setpoint("occupied_heating_setpoint", 15, 35, 0.5, access::ALL).with_system_mode(["off", "heat"], access::ALL, "Mode of this device").with_running_mode(["off", "heat"], access::STATE_GET, "The current running mode").with_local_temperature_calibration(-3, 3, 0.1, access::ALL).with_endpoint("l4"),
        e::numeric("min_setpoint_deadband", access::ALL).with_unit("C").with_description("Hysteresis setting").with_value_min(0).with_value_max(3).with_value_step(0.1).with_endpoint("l4"),
        e::enum_("sensor_type", access::ALL, ["3.3", "5", "6.8", "10", "12", "14.8", "15", "20", "33", "47"]).with_description("Type of sensor. Sensor resistance value (kOhm)").with_endpoint("l4"),
        e::binary("target_temp_first", access::ALL, true, false).with_description("Display current temperature or target temperature").with_endpoint("l4"),
    ],

    from_zigbee: [fz::thermostat(), local::fz_thermostat()],
    to_zigbee: [tz::thermostat_local_temperature(), tz::thermostat_system_mode(), tz::thermostat_running_mode(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_local_temperature_calibration(), local::tz_thermostat()],

    configure: [
        zcl::bind("hvacThermostat", #{ endpoint: 3 }),
        reporting::thermostat_temperature(#{ endpoint: 3 }),
        zcl::report("hvacThermostat", "localTemp", 60, 120, 50, #{ endpoint: 3 }),
        reporting::thermostat_occupied_heating_setpoint(#{ endpoint: 3 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 1, 120, 50, #{ endpoint: 3 }),
        reporting::thermostat_system_mode(#{ endpoint: 3 }),
        zcl::report("hvacThermostat", "systemMode", 1, 120, 1, #{ endpoint: 3 }),
        reporting::thermostat_running_mode(#{ endpoint: 3 }),
        zcl::report("hvacThermostat", "runningMode", 1, 120, 1, #{ endpoint: 3 }),
        zcl::read("hvacThermostat", ["localTemp", "occupiedHeatingSetpoint", "systemMode", "runningMode"], #{ endpoint: 3 }),
        zcl::read("hvacThermostat", [30464, 30465], #{ manufacturer_code: 0x7777, endpoint: 3 }),
        zcl::bind("hvacThermostat", #{ endpoint: 4 }),
        reporting::thermostat_temperature(#{ endpoint: 4 }),
        zcl::report("hvacThermostat", "localTemp", 60, 120, 50, #{ endpoint: 4 }),
        reporting::thermostat_occupied_heating_setpoint(#{ endpoint: 4 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 1, 120, 50, #{ endpoint: 4 }),
        reporting::thermostat_system_mode(#{ endpoint: 4 }),
        zcl::report("hvacThermostat", "systemMode", 1, 120, 1, #{ endpoint: 4 }),
        reporting::thermostat_running_mode(#{ endpoint: 4 }),
        zcl::report("hvacThermostat", "runningMode", 1, 120, 1, #{ endpoint: 4 }),
        zcl::read("hvacThermostat", ["localTemp", "occupiedHeatingSetpoint", "systemMode", "runningMode"], #{ endpoint: 4 }),
    ],
});
