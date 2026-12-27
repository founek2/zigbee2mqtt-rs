// NodOn TRV-4-1-00 — Thermostatic Radiateur Valve
// Port of the zigbee-herdsman-converters definition (src/devices/nodon.ts, "TRV-4-1-00").

// nodonTrvOptions
const TRV_OPTIONS = #{ manufacturer_code: 4151 };
// most severe first
const TRV_ERRORS = [["valve_blocked", 0x20], ["valve_too_slow", 0x10], ["adaptation_failed", 0x08], ["battery_low", 0x01], ["ok", 0x00]];

device(#{
    zigbee_model: ["TRV-4-1-00"],
    model: "TRV-4-1-00",
    vendor: "NodOn",
    description: "Thermostatic Radiateur Valve",
    ota: true,

    exposes: [
        e::child_lock(),
        e::climate().with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_pi_heating_demand(access::STATE_GET).with_local_temperature_calibration(-2.5, 2.5, 0.1, access::ALL).with_setpoint("occupied_heating_setpoint", 7.5, 28.5, 0.5, access::ALL).with_setpoint("unoccupied_heating_setpoint", 7.5, 28.5, 0.5, access::ALL).with_system_mode(["off", "auto", "heat"], access::ALL, "Mode of this device"),
        e::binary("mirror_display", access::ALL, "ON", "OFF").with_description("Mirror display of the thermostat. Useful when it is mounted in a way where the display is presented upside down."),
    ],

    from_zigbee: [
        fz::thermostat(#{ dont_map_pi_heating_demand: true }),
        // nodonTrvFz.host_flags
        #{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            let flags = msg.data.hostFlags;
            if flags == () { return; }
            #{
                child_lock: if (js_int(flags) & 0x80) != 0 { "LOCK" } else { "UNLOCK" },
                mirror_display: if (js_int(flags) & 0x02) != 0 { "ON" } else { "OFF" },
            }
        } },
    ],
    to_zigbee: [
        tz::thermostat_local_temperature(),
        tz::thermostat_pi_heating_demand(),
        tz::thermostat_local_temperature_calibration(),
        tz::thermostat_occupied_heating_setpoint(),
        tz::thermostat_unoccupied_heating_setpoint(),
        tz::thermostat_min_heat_setpoint_limit(),
        tz::thermostat_max_heat_setpoint_limit(),
        tz::thermostat_setpoint_raise_lower(),
        tz::thermostat_control_sequence_of_operation(),
        tz::thermostat_system_mode(),
        // nodonTrvTz.host_flags: only the requested bit changes, the other bits hold the operating
        // mode (off, boost, ..)
        #{ key: ["child_lock", "mirror_display"],
            convert_set: |key, value, meta| zcl::read_then(zcl::read("hvacThermostat", ["hostFlags"], global::TRV_OPTIONS), |values, meta| {
                let bit = if key == "child_lock" { 0x80 } else { 0x02 };
                let flags = js_int(values.hostFlags);
                // `hostFlags & ~bit`
                let flags = if value == "LOCK" || value == "ON" { flags | bit } else { flags & (-1 - bit) };
                let state = #{};
                state[key] = value;
                #{ actions: [zcl::write("hvacThermostat", [["hostFlags", flags]], global::TRV_OPTIONS)], state: state }
            }),
            convert_get: |key, meta| [zcl::read("hvacThermostat", ["hostFlags"], global::TRV_OPTIONS)] },
    ],

    extend: [
        custom_cluster("hvacThermostat", 513, #{ "trvMode": #{ id: 16384, type: 48, write: true }, "valvePosition": #{ id: 16385, type: 32, write: true }, "errorStatus": #{ id: 16386, type: 32 }, "currentHeatingSetpoint": #{ id: 16387, type: 41, write: true }, "hostFlags": #{ id: 16392, type: 34, write: true } }),
        battery(),
        enum_lookup(#{ name: "trv_mode", lookup: [["auto", 0], ["valve_position_mode", 1], ["manual", 2]], cluster: "hvacThermostat", attribute: #{ id: 16384, type: 48 }, description: "`manual` (default): the valve is regulated on the heating setpoint. `valve_position_mode`: the valve is directly controlled with `valve_position`, the display shows the valve opening and the buttons on the device are disabled.", manufacturer_code: 4151 }),
        numeric(#{ name: "valve_position", cluster: "hvacThermostat", attribute: #{ id: 16385, type: 32 }, description: "Directly control the radiator valve when `trv_mode` is set to `valve_position_mode`.The values range from 0 (valve closed) to 100 (valve fully open) in %.", value_min: 0, value_max: 100, value_step: 1, unit: "%", scale: 2.5, precision: 0, manufacturer_code: 4151 }),
        // nodonModernExtend.trvErrorStatus: a bitmap, the most severe error named
        without_from_zigbee(enum_lookup(#{ name: "error_status", lookup: global::TRV_ERRORS, cluster: "hvacThermostat", attribute: "errorStatus",
            description: "Error reported by the valve: `adaptation_failed` (E1), `valve_too_slow` (E2), `valve_blocked` (E3)",
            manufacturer_code: 4151, access: "STATE_GET", entity_category: "diagnostic" })),
        extend(#{ from_zigbee: [#{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            let status = msg.data.errorStatus;
            if status == () { return; }
            let error = "ok";
            for entry in global::TRV_ERRORS {
                if (js_int(status) & entry[1]) != 0 { error = entry[0]; break; }
            }
            #{ error_status: error }
        } }] }),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "pIHeatingDemand", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "unoccupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", #{ id: 0x4008, type: "uint24" }, 0, 3600, 1, #{ manufacturer_code: 0x1037, endpoint: 1 }),
    ],
});
