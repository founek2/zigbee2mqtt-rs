// Atlantic Group 100052992400 — Nirvana+ connected radiator horizontal 750W
// Port of the zigbee-herdsman-converters definition (src/devices/atlantic.ts, "100052992400").

device(#{
    zigbee_model: ["100052992400", "100052992500", "100052992700"],
    model: "100052992400",
    vendor: "Atlantic Group",
    description: "Nirvana+ connected radiator horizontal 750W",
    white_label: [
        #{ vendor: "Atlantic Group", model: "100052992500", description: "Nirvana+ connected radiator horizontal 1000W", fingerprint: [#{ model_id: "100052992500" }, #{ model_id: "100052992500\u0000" }] },
        #{ vendor: "Atlantic Group", model: "100052992700", description: "Nirvana+ connected radiator horizontal 1500W", fingerprint: [#{ model_id: "100052992700" }, #{ model_id: "100052992700\u0000" }] },
    ],

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["230", 230], ["232", 232]], multi_endpoint_skip: ["local_temperature", "occupied_heating_setpoint", "system_mode", "running_mode", "control_sequence_of_operation", "abs_min_heat_setpoint_limit", "abs_max_heat_setpoint_limit", "min_heat_setpoint_limit", "max_heat_setpoint_limit", "temperature_setpoint_hold", "temperature_setpoint_hold_duration", "programming_operation_mode", "keypad_lockout", "temperature_display_mode", "occupancy", "power", "energy"] }),
        identify(),
        thermostat(#{ local_temperature: #{  }, setpoints: #{ values: #{ "occupiedHeatingSetpoint": #{ "min": 7, "max": 30, "step": 0.5 } } }, system_mode: #{ values: ["off", "heat"] } }),
        occupancy(),
        electricity_meter(#{ power: #{ cluster: "electrical", multiplier: 1, divisor: 1 }, energy: #{ multiplier: 1, divisor: 1000, max: "1_HOUR" }, voltage: false, current: false }),
        thermostat_ui(#{ endpoint_names: ["230"] }),
    ],
});
