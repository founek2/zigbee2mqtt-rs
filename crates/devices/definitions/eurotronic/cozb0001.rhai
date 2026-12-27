// Eurotronic COZB0001 — Comet Zigbee wireless heater thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/eurotronic.ts, "COZB0001").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "SPZB0001", manufacturer_name: "Eurotronic", date_code: "20221110" },
        #{ model_id: "SPZB0001", manufacturer_name: "Eurotronic", date_code: "20240821" },
        #{ model_id: "SPZB0001", manufacturer_name: "Eurotronic", date_code: "20241105" },
        #{ model_id: "SPZB0001", manufacturer_name: "Eurotronic", date_code: "20240315" },
        #{ model_id: "SPZB0001", manufacturer_name: "Eurotronic", date_code: "20231019" },
    ],
    model: "COZB0001",
    vendor: "Eurotronic",
    description: "Comet Zigbee wireless heater thermostat",
    ota: true,

    exposes: [
        e::battery(),
        e::child_lock(),
        e::climate().with_setpoint("occupied_heating_setpoint", 8, 28, 0.5, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["off", "auto", "heat"], access::ALL, "Mode of this device").with_running_state(["idle", "heat"], access::STATE_GET, "The current running state").with_local_temperature_calibration(-2.5, 2.5, 0.1, access::ALL).with_pi_heating_demand(access::STATE),
        e::enum_("trv_mode", access::ALL, [1, 2]).with_description("Select between direct control of the valve via the `valve_position` or automatic control of the valve based on the `current_heating_setpoint`. For manual control set the value to 1, for automatic control set the value to 2 (the default). When switched to manual mode the display shows a value from 0 (valve closed) to 100 (valve fully open) and the buttons on the device are disabled."),
        e::numeric("valve_position", access::ALL).with_description("Directly control the radiator valve when `trv_mode` is set to 1. The values range from 0 (valve closed) to 255 (valve fully open)").with_value_min(0).with_value_max(255),
        e::binary("mirror_display", access::ALL, "ON", "OFF").with_description("Mirror display of the thermostat. Useful when it is mounted in a way where the display is presented upside down."),
    ],

    from_zigbee: [local::fz_thermostat(true), fz::battery()],
    to_zigbee: [
        tz::thermostat_occupied_heating_setpoint(),
        tz::thermostat_unoccupied_heating_setpoint(),
        tz::thermostat_local_temperature_calibration(),
        local::tz_host_flags(),
        local::tz_error_status(),
        tz::thermostat_setpoint_raise_lower(),
        tz::thermostat_control_sequence_of_operation(),
        tz::thermostat_remote_sensing(),
        tz::thermostat_local_temperature(),
        tz::thermostat_running_state(),
        local::tz_current_heating_setpoint(),
        local::tz_trv_mode(),
        local::tz_valve_position(),
        local::tz_child_lock(),
        local::tz_mirror_display(),
    ],

    extend: [
        custom_cluster("hvacThermostat", 513, #{ "trvMode": #{ id: 16384, type: 48, write: true }, "valvePosition": #{ id: 16385, type: 32, write: true }, "errorStatus": #{ id: 16386, type: 32 }, "currentHeatingSetpoint": #{ id: 16387, type: 41, write: true }, "hostFlags": #{ id: 16392, type: 34, write: true } }),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        reporting::thermostat_temperature(#{ endpoint: 1 }),
        reporting::thermostat_pi_heating_demand(#{ endpoint: 1 }),
        reporting::thermostat_occupied_heating_setpoint(#{ endpoint: 1 }),
        reporting::thermostat_unoccupied_heating_setpoint(#{ endpoint: 1 }),
        zcl::report("hvacThermostat", "currentHeatingSetpoint", 0, 3600, 25, #{ manufacturer_code: 0x1037, endpoint: 1 }),
        zcl::report("hvacThermostat", "hostFlags", 0, 3600, 1, #{ manufacturer_code: 0x1037, endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 1, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
