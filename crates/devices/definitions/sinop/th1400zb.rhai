// Sinopé TH1400ZB — Zigbee low volt thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/sinope.ts, "TH1400ZB").

import "local";

device(#{
    zigbee_model: ["TH1400ZB"],
    model: "TH1400ZB",
    vendor: "Sinopé",
    description: "Zigbee low volt thermostat",

    exposes: [
        e::climate().with_setpoint("occupied_heating_setpoint", 5, 36, 0.5, access::ALL).with_setpoint("unoccupied_heating_setpoint", 5, 36, 0.5, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["off", "heat"], access::ALL, "Mode of this device").with_pi_heating_demand(access::STATE).with_running_state(["idle", "heat"], access::STATE, "The current running state"),
        e::numeric("max_heat_setpoint_limit", access::ALL).with_unit("°C").with_description("Maximum Heating set point limit").with_value_min(5).with_value_max(36).with_value_step(0.5),
        e::numeric("min_heat_setpoint_limit", access::ALL).with_unit("°C").with_description("Minimum Heating set point limit").with_value_min(5).with_value_max(36).with_value_step(0.5),
        e::enum_("thermostat_occupancy", access::ALL, ["unoccupied", "occupied"]).with_description("Occupancy state of the thermostat"),
        e::enum_("second_display_mode", access::ALL, ["auto", "setpoint", "outdoor temp"]).with_description("Displays the outdoor temperature and then returns to the set point in \"auto\" mode, or clears in \"outdoor temp\" mode when expired."),
        e::numeric("thermostat_outdoor_temperature", access::ALL).with_unit("°C").with_description("Outdoor temperature for the secondary display").with_value_min(-99.5).with_value_max(99.5).with_value_step(0.5),
        e::numeric("outdoor_temperature_timeout", access::ALL).with_unit("s").with_description("Time in seconds after which the outdoor temperature is considered to have expired").with_value_min(30).with_value_max(64800).with_preset("15 min", 900, "15 minutes").with_preset("30 min", 1800, "30 minutes").with_preset("1 hour", 3600, "1 hour"),
        e::binary("enable_outdoor_temperature", access::ALL, "ON", "OFF").with_description("DEPRECATED: Use second_display_mode or control via outdoor_temperature_timeout"),
        e::enum_("temperature_display_mode", access::ALL, ["celsius", "fahrenheit"]).with_description("The temperature format displayed on the thermostat screen"),
        e::enum_("time_format", access::ALL, ["24h", "12h"]).with_description("The time format featured on the thermostat display"),
        e::enum_("backlight_auto_dim", access::ALL, ["on_demand", "sensing"]).with_description("The display backlight behavior"),
        e::enum_("keypad_lockout", access::ALL, ["unlock", "lock1"]).with_description("Enables or disables the device’s buttons"),
        e::numeric("connected_load", access::ALL).with_unit("W").with_description("The power in watts of the electrical load connected to the device").with_value_min(1).with_value_max(20000),
        e::enum_("floor_control_mode", access::ALL, ["ambiant", "floor"]).with_description("Control mode using floor or ambient temperature"),
        e::numeric("floor_max_heat_setpoint", access::ALL).with_unit("°C").with_description("The maximum floor temperature limit of the floor when in ambient control mode").with_value_min(7).with_value_max(36).with_value_step(0.5).with_preset("off", "off", "Use minimum permitted value"),
        e::numeric("floor_min_heat_setpoint", access::ALL).with_unit("°C").with_description("The minimum floor temperature limit of the floor when in ambient control mode").with_value_min(5).with_value_max(34).with_value_step(0.5).with_preset("off", "off", "Use minimum permitted value"),
        e::numeric("ambiant_max_heat_setpoint", access::ALL).with_unit("°C").with_description("The maximum ambient temperature limit when in floor control mode").with_value_min(5).with_value_max(36).with_value_step(0.5).with_preset("off", "off", "Use minimum permitted value"),
        e::enum_("floor_temperature_sensor", access::ALL, ["10k", "12k"]).with_description("The floor sensor"),
        e::enum_("main_cycle_output", access::ALL, ["15_sec", "5_min", "10_min", "15_min", "20_min", "30_min"]).with_description("The length of the control cycle according to the type of load connected to the thermostats"),
        e::enum_("aux_cycle_output", access::ALL, ["off", "15_sec", "5_min", "10_min", "15_min", "20_min", "30_min"]).with_description("The length of the control cycle according to the type of auxiliary load connected to the thermostats"),
        e::binary("pump_protection", access::ALL, "ON", "OFF").with_description("This function prevents the seizure of the pump"),
        e::numeric("aux_connected_load", access::ALL).with_unit("W").with_description("The power in watts of the heater connected to the auxiliary output of the thermostat").with_value_min(0).with_value_max(20000),
        e::numeric("floor_temperature", access::STATE).with_unit("°C").with_description("Floor temperature (read-only, poll on demand)"),
        e::numeric("room_temperature", access::STATE).with_unit("°C").with_description("Room temperature (read-only, poll on demand)"),
    ],

    from_zigbee: [local::fz_thermostat(), extend(#{ responders: [local::floor_room_responder()] }), local::fz_sinope(), fz::hvac_user_interface(), fz::electrical_measurement(), fz::metering()],
    to_zigbee: [tz::thermostat_local_temperature(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_unoccupied_heating_setpoint(), tz::thermostat_temperature_display_mode(), tz::thermostat_keypad_lockout(), tz::thermostat_system_mode(), local::tz_backlight_autodim(), local::tz_thermostat_time(), local::tz_time_format(), local::tz_enable_outdoor_temperature(), local::tz_second_display_mode(), local::tz_thermostat_outdoor_temperature(), local::tz_outdoor_temperature_timeout(), local::tz_thermostat_occupancy(), local::tz_floor_control_mode(), local::tz_ambiant_max_heat_setpoint(), local::tz_floor_min_heat_setpoint(), local::tz_floor_max_heat_setpoint(), local::tz_temperature_sensor(), tz::thermostat_min_heat_setpoint_limit(), tz::thermostat_max_heat_setpoint_limit(), local::tz_connected_load(), local::tz_aux_connected_load(), local::tz_main_cycle_output(), local::tz_aux_cycle_output(), local::tz_pump_protection()],

    extend: [
        custom_cluster("manuSpecificSinope", 65281, #{ "keypadLockout": #{ id: 2, type: 48, write: true, max: 255 }, "firmwareVersion": #{ id: 4, type: 66, write: true }, "outdoorTempToDisplay": #{ id: 16, type: 41, write: true, max: 65535 }, "outdoorTempToDisplayTimeout": #{ id: 17, type: 33, write: true, max: 65535 }, "secondScreenBehavior": #{ id: 18, type: 48, write: true, max: 255 }, "currentTimeToDisplay": #{ id: 32, type: 35, write: true, max: 4294967295 }, "ledIntensityOn": #{ id: 82, type: 32, write: true, max: 255 }, "ledIntensityOff": #{ id: 83, type: 32, write: true, max: 255 }, "ledColorOn": #{ id: 80, type: 34, write: true, max: 16777215 }, "ledColorOff": #{ id: 81, type: 34, write: true, max: 16777215 }, "onLedIntensity": #{ id: 82, type: 32, write: true, max: 255 }, "offLedIntensity": #{ id: 83, type: 32, write: true, max: 255 }, "actionReport": #{ id: 84, type: 48, write: true, max: 255 }, "minimumBrightness": #{ id: 85, type: 33, write: true, max: 65535 }, "connectedLoadRM": #{ id: 96, type: 33, write: true, max: 65535 }, "currentLoad": #{ id: 112, type: 24, write: true }, "ecoMode": #{ id: 113, type: 40, write: true, min: -128, max: 127, "default": -128 }, "ecoMode1": #{ id: 114, type: 32, write: true, max: 255, "default": 255 }, "ecoMode2": #{ id: 115, type: 32, write: true, max: 255, "default": 255 }, "unknown": #{ id: 117, type: 27, write: true, max: 4294967295 }, "drConfigWaterTempMin": #{ id: 118, type: 32, write: true, max: 255 }, "drConfigWaterTempTime": #{ id: 119, type: 32, write: true, max: 255, "default": 2 }, "drWTTimeOn": #{ id: 120, type: 33, write: true, max: 65535 }, "unknown1": #{ id: 128, type: 35, max: 4294967295 }, "dimmerTimmer": #{ id: 160, type: 35, write: true, max: 4294967295 }, "unknown2": #{ id: 256, type: 32, max: 255 }, "floorControlMode": #{ id: 261, type: 48, write: true, max: 255 }, "auxOutputMode": #{ id: 262, type: 48, write: true, max: 255 }, "floorTemperature": #{ id: 263, type: 41, write: true, max: 65535 }, "ambiantMaxHeatSetpointLimit": #{ id: 264, type: 41, write: true, max: 65535 }, "floorMinHeatSetpointLimit": #{ id: 265, type: 41, write: true, max: 65535 }, "floorMaxHeatSetpointLimit": #{ id: 266, type: 41, write: true, max: 65535 }, "temperatureSensor": #{ id: 267, type: 48, write: true, max: 255 }, "floorLimitStatus": #{ id: 268, type: 48, write: true, max: 255 }, "roomTemperature": #{ id: 269, type: 41, write: true, max: 65535 }, "timeFormatToDisplay": #{ id: 276, type: 48, write: true, max: 255 }, "GFCiStatus": #{ id: 277, type: 48, write: true, max: 255 }, "auxConnectedLoad": #{ id: 280, type: 33, write: true, max: 255 }, "connectedLoad": #{ id: 281, type: 33, write: true, max: 65535 }, "pumpProtection": #{ id: 296, type: 32, write: true, max: 255 }, "unknown3": #{ id: 298, type: 48, write: true, max: 255, "default": 60 }, "currentSetpoint": #{ id: 299, type: 41, write: true, max: 65535 }, "reportLocalTemperature": #{ id: 301, type: 41, write: true, min: -32768, max: 32767 }, "flowMeterConfig": #{ id: 576, type: 72, write: true }, "coldLoadPickupStatus": #{ id: 643, type: 32, write: true, max: 255 } }, #{ manufacturer_code: 4508 }),
        custom_cluster("hvacThermostat", 513, #{ "sinopeOccupancy": #{ id: 1024, type: 48, manufacturer_code: 4508, write: true, max: 255 }, "sinopeMainCycleOutput": #{ id: 1025, type: 33, manufacturer_code: 4508, write: true, max: 65535 }, "sinopeBacklight": #{ id: 1026, type: 48, manufacturer_code: 4508, write: true, max: 255 }, "sinopeAuxCycleOutput": #{ id: 1028, type: 33, manufacturer_code: 4508, write: true, max: 65535 } }),
    ],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("genGroups", #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("hvacUserInterfaceCfg", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("manuSpecificSinope", #{ endpoint: 1 }),
        reporting::thermostat_temperature(#{ endpoint: 1 }),
        reporting::thermostat_occupied_heating_setpoint(#{ endpoint: 1 }),
        reporting::thermostat_pi_heating_demand(#{ endpoint: 1 }),
        zcl::optional(reporting::thermostat_system_mode(#{ endpoint: 1 })),
        zcl::read("hvacThermostat", ["occupiedHeatingSetpoint", "localTemp", "systemMode", "pIHeatingDemand", "maxHeatSetpointLimit", "minHeatSetpointLimit"], #{ endpoint: 1 }),
        zcl::read("hvacThermostat", ["sinopeBacklight", "sinopeMainCycleOutput", "sinopeAuxCycleOutput"], #{ manufacturer_code: 0x119c, endpoint: 1 }),
        zcl::read("hvacUserInterfaceCfg", ["keypadLockout", "tempDisplayMode"], #{ endpoint: 1 }),
        zcl::read("manuSpecificSinope", ["timeFormatToDisplay", "connectedLoad", "auxConnectedLoad", "floorControlMode", "floorMinHeatSetpointLimit", "floorMaxHeatSetpointLimit", "ambiantMaxHeatSetpointLimit", "outdoorTempToDisplayTimeout", "temperatureSensor", "pumpProtection"], #{ endpoint: 1 }),
        zcl::read("manuSpecificSinope", ["floorTemperature", "roomTemperature"], #{ manufacturer_code: 0x119c, endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 1, 65535, 100, #{ endpoint: 1 }),
    ],
});
