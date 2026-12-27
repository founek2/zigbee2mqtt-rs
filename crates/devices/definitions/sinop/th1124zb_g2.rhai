// Sinopé TH1124ZB-G2 — Zigbee line volt thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/sinope.ts, "TH1124ZB-G2").

import "local";

device(#{
    zigbee_model: ["TH1124ZB-G2"],
    model: "TH1124ZB-G2",
    vendor: "Sinopé",
    description: "Zigbee line volt thermostat",

    exposes: [
        e::climate().with_setpoint("occupied_heating_setpoint", 5, 30, 0.5, access::ALL).with_setpoint("unoccupied_heating_setpoint", 5, 30, 0.5, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["off", "heat"], access::ALL, "Mode of the thermostat").with_pi_heating_demand(access::STATE).with_running_state(["idle", "heat"], access::STATE, "The current running state"),
        e::enum_("thermostat_occupancy", access::ALL, ["unoccupied", "occupied"]).with_description("Occupancy state of the thermostat"),
        e::enum_("second_display_mode", access::ALL, ["auto", "setpoint", "outdoor temp"]).with_description("Displays the outdoor temperature and then returns to the set point in \"auto\" mode, or clears in \"outdoor temp\" mode when expired."),
        e::numeric("thermostat_outdoor_temperature", access::ALL).with_unit("°C").with_description("Outdoor temperature for the secondary display").with_value_min(-99.5).with_value_max(99.5).with_value_step(0.5),
        e::numeric("outdoor_temperature_timeout", access::ALL).with_unit("s").with_description("Time in seconds after which the outdoor temperature is considered to have expired").with_value_min(30).with_value_max(64800).with_preset("15 min", 900, "15 minutes").with_preset("30 min", 1800, "30 minutes").with_preset("1 hour", 3600, "1 hour"),
        e::binary("enable_outdoor_temperature", access::ALL, "ON", "OFF").with_description("DEPRECATED: Use second_display_mode or control via outdoor_temperature_timeout"),
        e::enum_("temperature_display_mode", access::ALL, ["celsius", "fahrenheit"]).with_description("The temperature format displayed on the thermostat screen"),
        e::enum_("time_format", access::ALL, ["24h", "12h"]).with_description("The time format featured on the thermostat display"),
        e::enum_("backlight_auto_dim", access::ALL, ["on_demand", "sensing", "off"]).with_description("Control backlight dimming behavior"),
        e::enum_("keypad_lockout", access::ALL, ["unlock", "lock1"]).with_description("Enables or disables the device’s buttons"),
        e::enum_("main_cycle_output", access::ALL, ["15_sec", "15_min"]).with_description("The length of the control cycle: 15_sec=normal 15_min=fan"),
        e::numeric("eco_mode", access::ALL).with_unit("°C").with_description("Adjusts temperature setpoint to fulfill demand response").with_value_min(-10).with_value_max(10).with_value_step(0.5).with_preset("disabled", -12.8, "Disables the eco mode"),
    ],

    from_zigbee: [local::fz_thermostat(), local::fz_sinope(), fz::hvac_user_interface()],
    to_zigbee: [tz::thermostat_local_temperature(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_unoccupied_heating_setpoint(), tz::thermostat_temperature_display_mode(), tz::thermostat_keypad_lockout(), tz::thermostat_system_mode(), local::tz_backlight_autodim(), local::tz_thermostat_time(), local::tz_time_format(), local::tz_enable_outdoor_temperature(), local::tz_second_display_mode(), local::tz_thermostat_outdoor_temperature(), local::tz_outdoor_temperature_timeout(), local::tz_thermostat_occupancy(), local::tz_main_cycle_output(), local::tz_eco_mode()],

    extend: [
        custom_cluster("manuSpecificSinope", 65281, #{ "keypadLockout": #{ id: 2, type: 48, write: true, max: 255 }, "firmwareVersion": #{ id: 4, type: 66, write: true }, "outdoorTempToDisplay": #{ id: 16, type: 41, write: true, max: 65535 }, "outdoorTempToDisplayTimeout": #{ id: 17, type: 33, write: true, max: 65535 }, "secondScreenBehavior": #{ id: 18, type: 48, write: true, max: 255 }, "currentTimeToDisplay": #{ id: 32, type: 35, write: true, max: 4294967295 }, "ledIntensityOn": #{ id: 82, type: 32, write: true, max: 255 }, "ledIntensityOff": #{ id: 83, type: 32, write: true, max: 255 }, "ledColorOn": #{ id: 80, type: 34, write: true, max: 16777215 }, "ledColorOff": #{ id: 81, type: 34, write: true, max: 16777215 }, "onLedIntensity": #{ id: 82, type: 32, write: true, max: 255 }, "offLedIntensity": #{ id: 83, type: 32, write: true, max: 255 }, "actionReport": #{ id: 84, type: 48, write: true, max: 255 }, "minimumBrightness": #{ id: 85, type: 33, write: true, max: 65535 }, "connectedLoadRM": #{ id: 96, type: 33, write: true, max: 65535 }, "currentLoad": #{ id: 112, type: 24, write: true }, "ecoMode": #{ id: 113, type: 40, write: true, min: -128, max: 127, "default": -128 }, "ecoMode1": #{ id: 114, type: 32, write: true, max: 255, "default": 255 }, "ecoMode2": #{ id: 115, type: 32, write: true, max: 255, "default": 255 }, "unknown": #{ id: 117, type: 27, write: true, max: 4294967295 }, "drConfigWaterTempMin": #{ id: 118, type: 32, write: true, max: 255 }, "drConfigWaterTempTime": #{ id: 119, type: 32, write: true, max: 255, "default": 2 }, "drWTTimeOn": #{ id: 120, type: 33, write: true, max: 65535 }, "unknown1": #{ id: 128, type: 35, max: 4294967295 }, "dimmerTimmer": #{ id: 160, type: 35, write: true, max: 4294967295 }, "unknown2": #{ id: 256, type: 32, max: 255 }, "floorControlMode": #{ id: 261, type: 48, write: true, max: 255 }, "auxOutputMode": #{ id: 262, type: 48, write: true, max: 255 }, "floorTemperature": #{ id: 263, type: 41, write: true, max: 65535 }, "ambiantMaxHeatSetpointLimit": #{ id: 264, type: 41, write: true, max: 65535 }, "floorMinHeatSetpointLimit": #{ id: 265, type: 41, write: true, max: 65535 }, "floorMaxHeatSetpointLimit": #{ id: 266, type: 41, write: true, max: 65535 }, "temperatureSensor": #{ id: 267, type: 48, write: true, max: 255 }, "floorLimitStatus": #{ id: 268, type: 48, write: true, max: 255 }, "roomTemperature": #{ id: 269, type: 41, write: true, max: 65535 }, "timeFormatToDisplay": #{ id: 276, type: 48, write: true, max: 255 }, "GFCiStatus": #{ id: 277, type: 48, write: true, max: 255 }, "auxConnectedLoad": #{ id: 280, type: 33, write: true, max: 255 }, "connectedLoad": #{ id: 281, type: 33, write: true, max: 65535 }, "pumpProtection": #{ id: 296, type: 32, write: true, max: 255 }, "unknown3": #{ id: 298, type: 48, write: true, max: 255, "default": 60 }, "currentSetpoint": #{ id: 299, type: 41, write: true, max: 65535 }, "reportLocalTemperature": #{ id: 301, type: 41, write: true, min: -32768, max: 32767 }, "flowMeterConfig": #{ id: 576, type: 72, write: true }, "coldLoadPickupStatus": #{ id: 643, type: 32, write: true, max: 255 } }, #{ manufacturer_code: 4508 }),
        custom_cluster("hvacThermostat", 513, #{ "sinopeOccupancy": #{ id: 1024, type: 48, manufacturer_code: 4508, write: true, max: 255 }, "sinopeMainCycleOutput": #{ id: 1025, type: 33, manufacturer_code: 4508, write: true, max: 65535 }, "sinopeBacklight": #{ id: 1026, type: 48, manufacturer_code: 4508, write: true, max: 255 }, "sinopeAuxCycleOutput": #{ id: 1028, type: 33, manufacturer_code: 4508, write: true, max: 65535 } }),
        electricity_meter(#{ energy: #{ divisor: 1000, multiplier: 1 } }),
    ],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("genGroups", #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("hvacUserInterfaceCfg", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("manuSpecificSinope", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::write_local_time("manuSpecificSinope", "currentTimeToDisplay", "uint32", #{ manufacturer_code: 0x119c, endpoint: 1 }),
        zcl::write("manuSpecificSinope", "secondScreenBehavior", "enum8", 0, #{ manufacturer_code: 0x119c, endpoint: 1 }),
        reporting::thermostat_temperature(#{ endpoint: 1 }),
        reporting::thermostat_pi_heating_demand(#{ endpoint: 1 }),
        reporting::thermostat_occupied_heating_setpoint(#{ endpoint: 1 }),
        reporting::thermostat_running_state(#{ endpoint: 1, min: 1, max: 65535 }),
        zcl::report("msTemperatureMeasurement", "tolerance", 1, 65535, 1, #{ endpoint: 1 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
        reporting::current_summ_delivered(#{ endpoint: 1, min: 60, max: 300, change: 10 }),
        reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", [
            #{ attribute: "rmsVoltage", min: 60, max: 300, change: 5 },
            #{ attribute: "rmsCurrent", min: 10, max: 60, change: 0.1 },
            #{ attribute: "activePower", min: 10, max: 60, change: 5 },
        ], #{ endpoint: 1 }),
        zcl::optional(reporting::thermostat_unoccupied_heating_setpoint(#{ endpoint: 1 })),
    ],
});
