// Schneider Electric CCTFR6100Z3 — Wiser radiator thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "CCTFR6100Z3").

import "local";

device(#{
    zigbee_model: ["CCTFR6100"],
    model: "CCTFR6100Z3",
    vendor: "Schneider Electric",
    description: "Wiser radiator thermostat",

    exposes: [
        e::climate().with_setpoint("occupied_heating_setpoint", 7, 30, 1, access::ALL).with_local_temperature(access::STATE, "Current temperature measured on the device").with_running_state(["idle", "heat"], access::STATE, "The current running state").with_pi_heating_demand(access::STATE),
    ],

    from_zigbee: [fz::thermostat(), fz::battery(), fz::hvac_user_interface(), local::fz_wiser_device_info()],
    to_zigbee: [tz::thermostat_occupied_heating_setpoint(), tz::thermostat_keypad_lockout()],

    extend: [
        custom_cluster("wiserDeviceInfo", 65027, #{ "deviceInfo": #{ id: 32, type: 66 } }),
    ],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("haDiagnostic", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "pIHeatingDemand", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacUserInterfaceCfg", "keypadLockout", 60, 3600, 1, #{ endpoint: 1 }),
    ],
});
