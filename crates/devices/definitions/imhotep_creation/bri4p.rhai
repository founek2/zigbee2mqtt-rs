// Imhotep Creation BRI4P — BRI4P Bridge for underfloor heating central and local thermostats
// Port of the zigbee-herdsman-converters definition (src/devices/imhotepcreation.ts, "BRI4P").

device(#{
    zigbee_model: ["BRI4P"],
    model: "BRI4P",
    vendor: "Imhotep Creation",
    description: "BRI4P Bridge for underfloor heating central and local thermostats",
    endpoints: #{ l1: 1, l2: 2, l3: 3, l4: 4, l5: 5, l6: 6, l7: 7, l8: 8, l9: 9, l10: 10, l11: 11, l12: 12, l13: 13, l14: 14, l15: 15, l16: 16 },
    multi_endpoint: true,

    exposes: |device, options| {
        let features = [];
        if !is_dummy_device(device) {
            for i in 1..=16 {
                if device.get_endpoint(i) != () {
                    let ep_name = `l${i}`;
                    features.push(e::climate().with_system_mode(["off", "cool", "heat"]).with_local_temperature().with_endpoint(ep_name));
                    features.push(e::climate().with_setpoint("occupied_heating_setpoint", 5, 30, 0.5, access::ALL).with_endpoint(ep_name));
                    features.push(e::numeric("min_heat_setpoint_limit", access::ALL).with_unit("°C")
                        .with_description("Minimum Heating set point limit").with_value_min(5).with_value_max(30).with_value_step(0.5).with_endpoint(ep_name));
                    features.push(e::numeric("max_heat_setpoint_limit", access::ALL).with_unit("°C")
                        .with_description("Maximum Heating set point limit").with_value_min(5).with_value_max(30).with_value_step(0.5).with_endpoint(ep_name));
                    features.push(e::climate().with_setpoint("occupied_cooling_setpoint", 5, 38, 0.5, access::ALL).with_endpoint(ep_name));
                    features.push(e::numeric("min_cool_setpoint_limit", access::ALL).with_unit("°C")
                        .with_description("Minimum Cooling point limit").with_value_min(5).with_value_max(38).with_value_step(0.5).with_endpoint(ep_name));
                    features.push(e::numeric("max_cool_setpoint_limit", access::ALL).with_unit("°C")
                        .with_description("Maximum Cooling set point limit").with_value_min(5).with_value_max(38).with_value_step(0.5).with_endpoint(ep_name));
                }
            }
        }
        features
    },

    from_zigbee: [fz::thermostat()],
    to_zigbee: [tz::thermostat_local_temperature(), tz::thermostat_system_mode(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_occupied_cooling_setpoint(), tz::thermostat_min_heat_setpoint_limit(), tz::thermostat_max_heat_setpoint_limit(), tz::thermostat_min_cool_setpoint_limit(), tz::thermostat_max_cool_setpoint_limit(), tz::thermostat_setpoint_raise_lower()],

    configure: [
        // each of the endpoints 1 to 20 the device has
        zcl::for_endpoints([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20], [
            zcl::bind("hvacThermostat"),
            zcl::report("hvacThermostat", "systemMode", 10, 3600, ()),
            zcl::report("hvacThermostat", "localTemp", 0, 3600, 10),
            zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10),
            zcl::report("hvacThermostat", "occupiedCoolingSetpoint", 0, 3600, 10),
            zcl::report("hvacThermostat", "minHeatSetpointLimit", 0, 3600, 10),
            zcl::report("hvacThermostat", "maxHeatSetpointLimit", 0, 3600, 10),
            zcl::report("hvacThermostat", "minCoolSetpointLimit", 0, 3600, 10),
            zcl::report("hvacThermostat", "maxCoolSetpointLimit", 0, 3600, 10),
            zcl::read("hvacThermostat", ["localTemp"]),
            zcl::read("hvacThermostat", ["systemMode"]),
            zcl::read("hvacThermostat", ["absMinHeatSetpointLimit"]),
            zcl::read("hvacThermostat", ["absMaxHeatSetpointLimit"]),
            zcl::read("hvacThermostat", ["minHeatSetpointLimit"]),
            zcl::read("hvacThermostat", ["maxHeatSetpointLimit"]),
            zcl::read("hvacThermostat", ["absMinCoolSetpointLimit"]),
            zcl::read("hvacThermostat", ["absMaxCoolSetpointLimit"]),
            zcl::read("hvacThermostat", ["minCoolSetpointLimit"]),
            zcl::read("hvacThermostat", ["maxCoolSetpointLimit"]),
            zcl::read("hvacThermostat", ["occupiedHeatingSetpoint"]),
            zcl::read("hvacThermostat", ["occupiedCoolingSetpoint"]),
        ]),
    ],
});
