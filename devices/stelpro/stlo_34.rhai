// Stello STLO-34 — Hilo thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/stello.ts, "STLO-34").
// In the Stelpro folder for the converters of stelpro.ts (devices/stelpro/base).

import "local";

device(#{
    zigbee_model: ["STLO-34"],
    model: "STLO-34",
    vendor: "Stello",
    description: "Hilo thermostat",

    exposes: [
        e::numeric("local_temperature", access::STATE_GET).with_unit("°C").with_description("Current temperature measured on the device"),
        e::enum_("keypad_lockout", access::ALL, ["unlock", "lock1", "lock2"]).with_description("Enables/disables physical input on the device"),
        e::power(),
        e::energy(),
        e::climate().with_setpoint("occupied_heating_setpoint", 5, 30, 0.5, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["heat"], access::ALL, "Mode of this device").with_running_state(["idle", "heat"], access::STATE_GET, "The current running state"),
        e::numeric("peak_demand_icon", access::SET).with_unit("hours").with_description("Set peak demand event icon for the specified number of hours").with_value_min(0).with_value_max(18),
        e::numeric("outdoor_temperature_display", access::SET).with_unit("°C").with_description("Outdoor temperature displayed on the thermostat").with_value_min(-32).with_value_max(199),
    ],

    from_zigbee: [local::fz_thermostat(), fz::hvac_user_interface(), #{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| if msg.data.power != () { #{ power: msg.data.power } } }, #{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| if msg.data.energy != () { #{ energy: msg.data.energy / 1000.0 } } }],
    to_zigbee: [tz::thermostat_local_temperature(), tz::thermostat_occupancy(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_temperature_display_mode(), tz::thermostat_keypad_lockout(), tz::thermostat_system_mode(), tz::thermostat_running_state(), local::tz_peak_demand_icon(), local::tz_outdoor_temperature_display()],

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
        zcl::set_power_source("Mains (single phase)"),
    ],
});
