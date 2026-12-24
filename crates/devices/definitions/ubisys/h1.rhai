// Ubisys H1 — Heating regulator
// Port of the zigbee-herdsman-converters definition (src/devices/ubisys.ts, "H1"), with the
// ubisysModernExtend extends of src/lib/ubisys.ts.

import "local";

device(#{
    zigbee_model: ["H1"],
    model: "H1",
    vendor: "Ubisys",
    description: "Heating regulator",
    ota: true,

    exposes: [
        e::climate()
            .with_system_mode(["off", "heat"], access::ALL)
            .with_running_mode(["off", "heat"])
            .with_setpoint("occupied_heating_setpoint", 7, 30, 0.5)
            .with_setpoint("unoccupied_heating_setpoint", 7, 30, 0.5)
            .with_local_temperature()
            .with_pi_heating_demand(access::STATE_GET)
            .with_weekly_schedule(["heat"]),
    ],

    // meta.thermostat.dontMapPIHeatingDemand
    from_zigbee: [fz::thermostat(#{ dont_map_pi_heating_demand: true }), fz::thermostat_weekly_schedule()],
    to_zigbee: [tz::thermostat_occupied_heating_setpoint(), tz::thermostat_unoccupied_heating_setpoint(),
                tz::thermostat_local_temperature(), tz::thermostat_system_mode(), tz::thermostat_weekly_schedule(),
                tz::thermostat_clear_weekly_schedule(), tz::thermostat_running_mode(),
                tz::thermostat_pi_heating_demand()],

    extend: [
        local::thermostat_cluster(),
        binary(#{ name: "open_window_state", cluster: "hvacThermostat", attribute: "ubisysOpenWindowState",
                  access: "STATE_GET", value_on: [true, 1], value_off: [false, 0],
                  description: "Presents the currently detected window state." }),
        vacation_mode(),
        numeric(#{ name: "local_temperature_offset", cluster: "hvacThermostat", attribute: "ubisysTemperatureOffset",
                   entity_category: "config", description: "Specifies the temperature offset for the locally measured temperature value.",
                   value_min: -10, value_max: 10, unit: "ºC" }),
        numeric(#{ name: "occupied_heating_default_setpoint", cluster: "hvacThermostat",
                   attribute: "ubisysDefaultOccupiedHeatingSetpoint", entity_category: "config",
                   description: "Specifies the default heating setpoint during occupancy, representing the targeted temperature when a recurring weekly schedule ends without a follow-up schedule.",
                   // the H1's interface uses 0.5 steps
                   scale: 100, value_step: 0.5, value_min: 7, value_max: 30, unit: "ºC" }),
        numeric(#{ name: "remote_temperature_duration", cluster: "hvacThermostat",
                   attribute: "ubisysRemoteTemperatureValidDuration", entity_category: "config",
                   description: "Specifies the duration period in seconds, during which a remotely measured temperature value remains valid since its reception as attribute report.",
                   value_min: 0, value_max: 86400, unit: "s" }),
        binary(#{ name: "open_window_detect", cluster: "hvacThermostat", attribute: "ubisysDetectOpenWindow",
                  entity_category: "config", value_on: [true, 1], value_off: [false, 0],
                  description: "Specifies whether the Open Window Detection is activated or deactivated." }),
        numeric(#{ name: "open_window_timeout", cluster: "hvacThermostat", attribute: "ubisysOpenWindowTimeout",
                   entity_category: "config",
                   description: "Specifies the maximum time duration in seconds for a detected open-window state. This attribute effectively defines how long a detected open-window state should last before H1 returns back to its default set point settings.",
                   value_min: 0, value_max: 86400, unit: "s" }),
        numeric(#{ name: "open_window_detection_periode", cluster: "hvacThermostat",
                   attribute: "ubisysOpenWindowDetectionPeriod", entity_category: "config",
                   description: "Specifies the time duration in minutes, within which the sharp temperature change must have taken place for the open window detection.",
                   value_min: 1, value_max: 180, unit: "m" }),
        numeric(#{ name: "open_window_sensitivity", cluster: "hvacThermostat", attribute: "ubisysOpenWindowSensitivity",
                   entity_category: "config",
                   description: "Specifies the temperature change threshold for the Open Window Detection. This is the point at which the H1 detects a significant temperature change indicating the detection of an open or closed window.",
                   scale: 100, value_step: 0.5, value_min: 1, value_max: 30, unit: "ºC" }),
        battery(#{ percentage: true, voltage: true, voltage_reporting: true, percentage_reporting: true }),
    ],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genTime", #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        // the temperature is in 0.5 degree steps; unoccupied_heating_setpoint can't be set on
        // the device itself, and reporting slots seem to be limited, so it isn't reported
        zcl::report("hvacThermostat", "systemMode", 10, 3600, (), #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "runningMode", 10, 3600, (), #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 50, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 50, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "pIHeatingDemand", 15, 3600, 1, #{ endpoint: 1 }),
        // configuring reporting on hvacThermostat triggers an immediate report, genPowerCfg not
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        // the device checks in every hour once in deep sleep: every 15 minutes (in quarter seconds)
        zcl::write("genPollCtrl", [["checkinInterval", 4 * 60 * 15]], #{ endpoint: 1 }),
    ],
});

// ubisysModernExtend.vacationMode(): written as ubisysVacationMode, read back as the occupancy
fn vacation_mode() {
    extend(#{
        exposes: [e::binary("vacation_mode", access::ALL, true, false)
            .with_description("When Vacation Mode is active the schedule is disabled and unoccupied_heating_setpoint is used.")],
        from_zigbee: [#{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                if msg.data.occupancy != () { #{ vacation_mode: msg.data.occupancy == 0 } }
            } }],
        to_zigbee: [#{ key: ["vacation_mode"],
            convert_set: |key, value, meta| {
                if type_of(value) == "bool" {
                    [zcl::write("hvacThermostat", [["ubisysVacationMode", if value { 1 } else { 0 }]], local::ubisys())]
                } else {
                    log_error("vacation_mode must be a boolean!");
                    []
                }
            },
            convert_get: |key, meta| [zcl::read("hvacThermostat", ["occupancy"])] }],
        configure: [zcl::setup_reporting(#{ cluster: "hvacThermostat", attribute: "occupancy",
            config: #{ min: 0, max: 3600, change: 0 }, access: "ALL" })],
    })
}
