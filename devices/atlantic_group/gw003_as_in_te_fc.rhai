// Atlantic Group GW003-AS-IN-TE-FC — Interface Naviclim for Takao air conditioners
// Port of the zigbee-herdsman-converters definition (src/devices/atlantic.ts, "GW003-AS-IN-TE-FC").

import "local";

device(#{
    zigbee_model: ["Adapter Zigbee FUJITSU"],
    model: "GW003-AS-IN-TE-FC",
    vendor: "Atlantic Group",
    description: "Interface Naviclim for Takao air conditioners",

    exposes: [
        e::enum_("programming_operation_mode", access::ALL, ["setpoint", "schedule", "schedule_with_preheat", "eco"]).with_description("Controls how programming affects the thermostat. Possible values: setpoint (only use specified setpoint), schedule (follow programmed setpoint schedule), schedule_with_preheat (follow programmed setpoint schedule with pre-heating). Changing this value does not clear programmed schedules."),
        e::climate().with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_setpoint("occupied_cooling_setpoint", 18, 30, 0.5, access::ALL).with_setpoint("occupied_heating_setpoint", 16, 30, 0.5, access::ALL).with_system_mode(["off", "heat", "cool", "auto", "dry", "fan_only"], access::ALL, "Mode of this device").with_preset(["activity", "boost", "eco"], "Mode of this device (similar to system_mode)").with_fan_mode(["low", "medium", "high", "auto"], access::ALL, "Mode of the fan").with_swing_mode(["on", "off"], access::STATE_SET, "Swing mode"),
        e::binary("quiet_fan", access::STATE_SET, true, false).with_description("Fan quiet mode"),
        e::enum_("ac_louver_position", access::STATE_SET, ["quarter_open", "half_open", "three_quarters_open", "fully_open"]).with_description("Ac louver position of this device"),
    ],

    from_zigbee: [fz::thermostat(), fz::fan()],
    to_zigbee: [local::tz_ac_louver_position(), local::tz_preset(), local::tz_quiet_fan(), local::tz_swing_mode(), tz::fan_mode(), tz::thermostat_local_temperature(), tz::thermostat_occupied_cooling_setpoint(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_programming_operation_mode(), tz::thermostat_system_mode()],

    extend: [
        custom_cluster("manuSpecificPhilips2", 64515, #{ "state": #{ id: 2, type: 65 } }, #{ manufacturer_code: 4107, commands: #{ "multiColor": #{ id: 0, parameters: [#{ "name": "data", "type": 1008 }] } } }),
    ],

    configure: [
        zcl::bind("hvacFanCtrl", #{ endpoint: 1 }),
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("hvacFanCtrl", #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("manuSpecificPhilips2", #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedCoolingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "systemMode", 10, 3600, (), #{ endpoint: 1 }),
        zcl::bind("haDiagnostic", #{ endpoint: 232 }),
    ],
});
