// Sunricher SR-ZG9093TRV — Zigbee thermostatic radiator valve
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts).
// The reportings and reads herdsman starts together (`Promise.all`) are sent one after another.
import "thermostat";

// `bindSuccess` of the configure loop
const BOUND = "configure_bound";

device(#{
    zigbee_model: ["ZG9340"],
    model: "SR-ZG9093TRV",
    vendor: "Sunricher",
    description: "Zigbee thermostatic radiator valve",

    exposes: [
        e::climate().with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_setpoint("current_heating_setpoint", 5, 35, 0.1, access::ALL).with_local_temperature_calibration(-30, 30, 0.5, access::ALL).with_preset(["off", "auto", "away", "sleep", "manual", "forced"], "Preset of the thermostat. Manual: comfort temp (20°C), Auto: schedule temp (see schedule), Away: eco temp (6°C), Sleep: night temp (17°C), Forced: temporary heating with configurable duration (default 300s)").with_system_mode(["off", "auto", "heat", "sleep"], access::ALL, "Mode of this device").with_running_state(["idle", "heat"], access::STATE_GET, "The current running state"),
    ],

    from_zigbee: [fz::thermostat()],
    to_zigbee: [tz::thermostat_local_temperature(), tz::thermostat_local_temperature_calibration(), tz::thermostat_running_state(), tz::thermostat_temperature_display_mode()],

    extend: [
        custom_cluster("hvacThermostat", 513, #{ "screenTimeout": #{ id: 4109, type: 32, manufacturer_code: 4644, write: true, max: 255 }, "antiFreezingTemp": #{ id: 4101, type: 32, manufacturer_code: 4644, write: true, max: 255 }, "temperatureDisplayMode": #{ id: 4104, type: 48, manufacturer_code: 4644, write: true, max: 255 }, "windowOpenCheck": #{ id: 4105, type: 32, manufacturer_code: 4644, write: true, max: 255 }, "hysteresis": #{ id: 4106, type: 32, manufacturer_code: 4644, write: true, max: 255 }, "windowOpenFlag": #{ id: 4107, type: 48, manufacturer_code: 4644, write: true, max: 255 }, "forcedHeatingTime": #{ id: 4110, type: 32, manufacturer_code: 4644, write: true, max: 255 }, "errorCode": #{ id: 8195, type: 24, manufacturer_code: 4644, write: true }, "awayOrBoostMode": #{ id: 8194, type: 48, manufacturer_code: 4644, write: true, max: 255 } }),
        thermostat::preset(),
        thermostat::current_heating_setpoint(),
        battery(),
        identify(),
        numeric(#{ name: "screen_timeout", cluster: "hvacThermostat", attribute: "screenTimeout", value_min: 10, value_max: 30, unit: "s", description: "Screen Timeout for Inactivity (excluding gateway config). Range: 10-30s, Default: 10s", access: "ALL", entity_category: "config" }),
        numeric(#{ name: "anti_freezing_temp", cluster: "hvacThermostat", attribute: "antiFreezingTemp", value_min: 0, value_max: 10, unit: "°C", description: "Anti Freezing(Low Temp) Mode Configuration. 0: disabled, 5~10: temperature (5°C by default)", access: "ALL", entity_category: "config" }),
        enum_lookup(#{ name: "temperature_display_mode", cluster: "hvacThermostat", attribute: "temperatureDisplayMode", lookup: [["set_temp", 1], ["room_temp", 2]], description: "Temperature Display Mode. 1: displays set temp, 2: displays room temp (default)", access: "ALL" }),
        numeric(#{ name: "window_open_check", cluster: "hvacThermostat", attribute: "windowOpenCheck", value_min: 0, value_max: 10, unit: "°C", description: "The temperature threshold for Window Open Detect, value range 0~10, unit is 1°C, 0 means disabled, default value is 5", access: "ALL", entity_category: "config" }),
        numeric(#{ name: "hysteresis", cluster: "hvacThermostat", attribute: "hysteresis", value_min: 5, value_max: 20, value_step: 0.1, unit: "°C", description: "Control hysteresis setting, range is 5-20, unit is 0.1°C, default value is 10. Because the sensor accuracy is 0.5°C, it is recommended not to set this value below 1°C to avoid affecting the battery life.", access: "ALL", entity_category: "config" }),
        binary(#{ name: "window_open_flag", cluster: "hvacThermostat", attribute: "windowOpenFlag", description: "Window open flag", value_on: ["opened", 1], value_off: ["not_opened", 0], access: "STATE_GET" }),
        numeric(#{ name: "forced_heating_time", cluster: "hvacThermostat", attribute: "forcedHeatingTime", value_min: 10, value_max: 90, unit: "10s", description: "Forced heating time, range 10~90, unit is 10s, default value is 30(300s)", access: "ALL", entity_category: "config" }),
        enum_lookup(#{ name: "error_code", cluster: "hvacThermostat", attribute: "errorCode", lookup: [["no_error", 0], ["motor_error", 4], ["motor_timeout", 5]], description: "Error code: 0=No hardware error, 4=Motor error (detected not running), 5=The motor runs exceeding the self-check time without finding the boundary", access: "STATE_GET" }),
        enum_lookup(#{ name: "temperature_display_unit", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 0, type: 48 }, lookup: [["celsius", 0], ["fahrenheit", 1]], description: "The temperature unit shown on the display", access: "ALL", entity_category: "config" }),
        thermostat::weekly_schedule(),
        thermostat::child_lock(),
    ],

    // herdsman's loop: up to 3 attempts, 2 s after the first failure and 4 s after the second;
    // the binds aren't repeated once they succeeded (`bindSuccess`)
    configure: [
        zcl::computed(|meta| { store_clear(meta, global::BOUND); [] }),
        zcl::retry(3, 2000, [
            zcl::computed(|meta| {
                if store_get(meta, global::BOUND) == true { return []; }
                let binds = ["genBasic", "genPowerCfg", "hvacThermostat", "hvacUserInterfaceCfg", "genTime"].map(|c| zcl::bind(c, #{ endpoint: 1 }));
                binds + [zcl::computed(|meta| { store_put(meta, global::BOUND, true); [] })]
            }),
            zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 1 }),
            zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
            zcl::report("hvacThermostat", "unoccupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
            zcl::report("hvacThermostat", "runningState", 0, 3600, 0, #{ endpoint: 1 }),
            zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
            zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
            zcl::report("hvacUserInterfaceCfg", "tempDisplayMode", 10, 60, (), #{ endpoint: 1 }),
            zcl::report("hvacThermostat", "screenTimeout", 10, 60, (), #{ endpoint: 1 }),
            zcl::report("hvacThermostat", "antiFreezingTemp", 10, 60, (), #{ endpoint: 1 }),
            zcl::report("hvacThermostat", "temperatureDisplayMode", 10, 60, (), #{ endpoint: 1 }),
            zcl::report("hvacThermostat", "windowOpenCheck", 10, 60, (), #{ endpoint: 1 }),
            zcl::report("hvacThermostat", "hysteresis", 10, 60, (), #{ endpoint: 1 }),
            zcl::report("hvacThermostat", "windowOpenFlag", 10, 60, (), #{ endpoint: 1 }),
            zcl::report("hvacThermostat", "forcedHeatingTime", 10, 60, (), #{ endpoint: 1 }),
            zcl::read("hvacUserInterfaceCfg", ["tempDisplayMode"], #{ endpoint: 1 }),
            zcl::read("hvacThermostat", ["localTemp", "runningState"], #{ endpoint: 1 }),
            zcl::read("hvacThermostat", ["screenTimeout", "antiFreezingTemp", "temperatureDisplayMode", "windowOpenCheck", "hysteresis", "windowOpenFlag", "forcedHeatingTime", "errorCode"], #{ endpoint: 1 }),
            // syncTimeWithTimeZone(endpoint): UTC seconds since 2000 and the zone's offset; a
            // failure is only logged
            zcl::attempt([zcl::computed(|meta| [zcl::write("genTime", [
                ["time", math_round((date_now() - 946684800000) / 1000.0)],
                ["timeZone", timezone_offset() * -1 * 60],
            ], #{ endpoint: 1 })])], []),
        ], #{ growing_pause: true, warn: "Configure attempt {attempt} failed: {error}", exhausted: "Failed to configure device after {attempts} attempts" }),
    ],
});
