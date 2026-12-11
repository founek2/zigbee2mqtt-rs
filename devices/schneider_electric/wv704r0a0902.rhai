// Schneider Electric WV704R0A0902 — Wiser radiator thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "WV704R0A0902").

import "local";

device(#{
    zigbee_model: ["iTRV"],
    model: "WV704R0A0902",
    vendor: "Schneider Electric",
    description: "Wiser radiator thermostat",
    ota: true,

    exposes: [
        e::climate().with_setpoint("occupied_heating_setpoint", 5, 30, 0.5, access::ALL).with_local_temperature(access::STATE, "Current temperature measured on the device").with_running_state(["idle", "heat"], access::STATE, "The current running state").with_pi_heating_demand(access::STATE),
        e::battery(),
        e::battery_voltage(),
        e::enum_("keypad_lockout", access::ALL, ["unlock", "lock1", "lock2"]).with_description("Enables/disables physical input on the device"),
    ],

    from_zigbee: [fz::thermostat(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3200 } }), fz::hvac_user_interface(), local::fz_wiser_device_info()],
    to_zigbee: [tz::thermostat_occupied_heating_setpoint(), tz::thermostat_keypad_lockout()],

    extend: [
        custom_cluster("wiserDeviceInfo", 65027, #{ "deviceInfo": #{ id: 32, type: 66 } }),
    ],

    configure: [
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "pIHeatingDemand", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacUserInterfaceCfg", "keypadLockout", 60, 3600, 1, #{ endpoint: 1 }),
    ],
});
