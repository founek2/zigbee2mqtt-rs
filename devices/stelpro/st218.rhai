// Stelpro ST218 — Ki convector, line-voltage thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/stelpro.ts, "ST218").

import "local";

device(#{
    zigbee_model: ["ST218", "SonomaStyle"],
    model: "ST218",
    vendor: "Stelpro",
    description: "Ki convector, line-voltage thermostat",
    white_label: [
        #{ vendor: "Stelpro", model: "SonomaStyle", description: "Style Fan Heater", fingerprint: [#{ model_id: "SonomaStyle" }] },
    ],

    exposes: [
        e::numeric("local_temperature", access::STATE_GET).with_unit("°C").with_description("Current temperature measured on the device"),
        e::enum_("keypad_lockout", access::ALL, ["unlock", "lock1", "lock2"]).with_description("Enables/disables physical input on the device"),
        e::climate().with_setpoint("occupied_heating_setpoint", 5, 30, 0.5, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["off", "auto", "heat"], access::ALL, "Mode of this device").with_running_state(["idle", "heat"], access::STATE_GET, "The current running state").with_pi_heating_demand(access::STATE),
    ],

    from_zigbee: [local::fz_thermostat(), fz::hvac_user_interface()],
    to_zigbee: [tz::thermostat_local_temperature(), tz::thermostat_occupancy(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_temperature_display_mode(), tz::thermostat_keypad_lockout(), tz::thermostat_system_mode(), tz::thermostat_running_state(), local::tz_outdoor_temperature_display()],

    extend: [
        custom_cluster("hvacThermostat", 513, #{ "stelproOutdoorTemp": #{ id: 16385, type: 41 }, "power": #{ id: 16392, type: 33 }, "energy": #{ id: 16393, type: 35 }, "stelproSystemMode": #{ id: 16412, type: 48 }, "peakDemandIcon": #{ id: 16645, type: 33 } }),
    ],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 25 }),
        zcl::bind("genIdentify", #{ endpoint: 25 }),
        zcl::bind("genGroups", #{ endpoint: 25 }),
        zcl::bind("hvacThermostat", #{ endpoint: 25 }),
        zcl::bind("hvacUserInterfaceCfg", #{ endpoint: 25 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 25 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 25 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 25 }),
        zcl::report("hvacThermostat", "systemMode", 10, 3600, (), #{ endpoint: 25 }),
        zcl::report("hvacThermostat", "pIHeatingDemand", 0, 3600, 10, #{ endpoint: 25 }),
        zcl::report("hvacUserInterfaceCfg", "keypadLockout", 10, 3600, (), #{ endpoint: 25 }),
        zcl::report("hvacThermostat", "stelproSystemMode", 60, 3600, 1, #{ endpoint: 25 }),
    ],
});
