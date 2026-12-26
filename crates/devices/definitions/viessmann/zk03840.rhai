// Viessmann ZK03840 — ViCare radiator thermostat valve
// Port of the zigbee-herdsman-converters definition (src/devices/viessmann.ts, "ZK03840").

device(#{
    zigbee_model: ["7637434"],
    model: "ZK03840",
    vendor: "Viessmann",
    description: "ViCare radiator thermostat valve",

    exposes: [
        e::climate().with_setpoint("occupied_heating_setpoint", 7, 30, 1, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["heat", "sleep"], access::ALL, "Mode of this device").with_weekly_schedule(["heat"]),
        e::binary("window_open", access::STATE_GET, true, false).with_description("Detected by sudden temperature drop or set manually."),
        e::binary("window_open_force", access::ALL, true, false).with_description("Manually set window_open, ~1 minute to take affect."),
        e::enum_("keypad_lockout", access::ALL, ["unlock", "lock1", "lock2"]).with_description("Enables/disables physical input on the device"),
        e::battery(),
    ],

    from_zigbee: [
        #{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               // fz.thermostat's result is an object even when empty, so the checks below always run
               let result = fz::thermostat().convert(msg, meta) ?? #{};
               // ViessMann TRVs report piHeatingDemand from 0-5: left out, though still reported
               result.remove("pi_heating_demand");
               let d = msg.data;
               // viessmannWindowOpenInternal: 3 window open (OO on display, no heating), 4 window open
               // (OO on display, heating); 0-2, 5 unknown
               if d.viessmannWindowOpenInternal != () {
                   result.window_open = d.viessmannWindowOpenInternal == 3 || d.viessmannWindowOpenInternal == 4;
               }
               if d.viessmannWindowOpenForce != () { result.window_open_force = d.viessmannWindowOpenForce == 1; }
               // viessmannAssemblyMode: 0 TRV installed, 1 TRV ready to install (-- on display)
               if d.viessmannAssemblyMode != () { result.assembly_mode = d.viessmannAssemblyMode == 1; }
               result
           } },
        fz::battery(),
        fz::hvac_user_interface(),
    ],
    to_zigbee: [
        tz::thermostat_local_temperature(),
        tz::thermostat_occupied_heating_setpoint(),
        tz::thermostat_control_sequence_of_operation(),
        tz::thermostat_system_mode(),
        tz::thermostat_keypad_lockout(),
        #{ key: ["window_open"], convert_get: |key, meta| [zcl::read("hvacThermostat", ["viessmannWindowOpenInternal"], #{ manufacturer_code: 0x1221 })] },
        #{ key: ["window_open_force"],
           convert_set: |key, value, meta| {
               if type_of(value) == "bool" {
                   return #{ actions: [zcl::write("hvacThermostat", [["viessmannWindowOpenForce", if value { 1 } else { 0 }]], #{ manufacturer_code: 0x1221 })],
                             state: #{ window_open_force: value } };
               }
               log_error("window_open_force must be a boolean!");
               []
           },
           convert_get: |key, meta| [zcl::read("hvacThermostat", ["viessmannWindowOpenForce"], #{ manufacturer_code: 0x1221 })] },
        #{ key: ["assembly_mode"], convert_get: |key, meta| [zcl::read("hvacThermostat", ["viessmannAssemblyMode"], #{ manufacturer_code: 0x1221 })] },
        tz::thermostat_weekly_schedule(),
        tz::thermostat_clear_weekly_schedule(),
    ],

    extend: [
        custom_cluster("hvacThermostat", 513, #{ "viessmannWindowOpenInternal": #{ id: 16384, type: 48, manufacturer_code: 4641, write: true, max: 255 }, "viessmannWindowOpenForce": #{ id: 16387, type: 16, manufacturer_code: 4641, write: true }, "viessmannAssemblyMode": #{ id: 16402, type: 16, manufacturer_code: 4641, write: true } }),
    ],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("genTime", #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "pIHeatingDemand", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "viessmannWindowOpenInternal", 60, 3600, 1, #{ manufacturer_code: 0x1221, endpoint: 1 }),
        zcl::read("hvacThermostat", ["viessmannWindowOpenForce"], #{ manufacturer_code: 0x1221, endpoint: 1 }),
        zcl::read("hvacUserInterfaceCfg", ["keypadLockout"], #{ endpoint: 1 }),
    ],
});
