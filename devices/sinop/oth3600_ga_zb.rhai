// Ouellet OTH3600-GA-ZB — Zigbee smart floor heating thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/sinope.ts, "OTH3600-GA-ZB").
// In the Sinopé folder for the converters of sinope.ts (devices/sinop/base).

import "local";

device(#{
    zigbee_model: ["OTH3600-GA-ZB"],
    model: "OTH3600-GA-ZB",
    vendor: "Ouellet",
    description: "Zigbee smart floor heating thermostat",

    exposes: [
        e::enum_("second_display_mode", access::ALL, ["auto", "setpoint", "outdoor temp"]).with_description("Displays the outdoor temperature and then returns to the set point in \"auto\" mode, or clears in \"outdoor temp\" mode when expired."),
        e::numeric("thermostat_outdoor_temperature", access::ALL).with_unit("°C").with_description("Outdoor temperature for the secondary display").with_value_min(-99.5).with_value_max(99.5).with_value_step(0.5),
        e::numeric("outdoor_temperature_timeout", access::ALL).with_unit("s").with_description("Time in seconds after which the outdoor temperature is considered to have expired").with_value_min(30).with_value_max(64800).with_preset("15 min", 900, "15 minutes").with_preset("30 min", 1800, "30 minutes").with_preset("1 hour", 3600, "1 hour"),
        e::voltage().with_access(access::STATE_GET),
        e::current().with_access(access::STATE_GET),
        e::power().with_access(access::STATE_GET),
        e::enum_("running_state", access::STATE_GET, ["idle", "heat"]).with_description("Heating state calculated from PI heating demand"),
    ],

    from_zigbee: [local::fz_sinope(), local::fz_ouellet_electrical_measurement(), local::fz_ouellet_heating_demand()],
    to_zigbee: [local::tz_second_display_mode(), local::tz_thermostat_outdoor_temperature(), local::tz_outdoor_temperature_timeout(), local::tz_ouellet_electrical_measurements()],

    extend: [
        custom_cluster("manuSpecificSinope", 65281, #{ "keypadLockout": #{ id: 2, type: 48 }, "firmwareVersion": #{ id: 4, type: 66 }, "outdoorTempToDisplay": #{ id: 16, type: 41 }, "outdoorTempToDisplayTimeout": #{ id: 17, type: 33 }, "secondScreenBehavior": #{ id: 18, type: 48 }, "currentTimeToDisplay": #{ id: 32, type: 35 }, "ledIntensityOn": #{ id: 82, type: 32 }, "ledIntensityOff": #{ id: 83, type: 32 }, "ledColorOn": #{ id: 80, type: 34 }, "ledColorOff": #{ id: 81, type: 34 }, "onLedIntensity": #{ id: 82, type: 32 }, "offLedIntensity": #{ id: 83, type: 32 }, "actionReport": #{ id: 84, type: 48 }, "minimumBrightness": #{ id: 85, type: 33 }, "connectedLoadRM": #{ id: 96, type: 33 }, "currentLoad": #{ id: 112, type: 24 }, "ecoMode": #{ id: 113, type: 40 }, "ecoMode1": #{ id: 114, type: 32 }, "ecoMode2": #{ id: 115, type: 32 }, "unknown": #{ id: 117, type: 27 }, "drConfigWaterTempMin": #{ id: 118, type: 32 }, "drConfigWaterTempTime": #{ id: 119, type: 32 }, "drWTTimeOn": #{ id: 120, type: 33 }, "unknown1": #{ id: 128, type: 35 }, "dimmerTimmer": #{ id: 160, type: 35 }, "unknown2": #{ id: 256, type: 32 }, "floorControlMode": #{ id: 261, type: 48 }, "auxOutputMode": #{ id: 262, type: 48 }, "floorTemperature": #{ id: 263, type: 41 }, "ambiantMaxHeatSetpointLimit": #{ id: 264, type: 41 }, "floorMinHeatSetpointLimit": #{ id: 265, type: 41 }, "floorMaxHeatSetpointLimit": #{ id: 266, type: 41 }, "temperatureSensor": #{ id: 267, type: 48 }, "floorLimitStatus": #{ id: 268, type: 48 }, "roomTemperature": #{ id: 269, type: 41 }, "timeFormatToDisplay": #{ id: 276, type: 48 }, "GFCiStatus": #{ id: 277, type: 48 }, "auxConnectedLoad": #{ id: 280, type: 33 }, "connectedLoad": #{ id: 281, type: 33 }, "pumpProtection": #{ id: 296, type: 32 }, "unknown3": #{ id: 298, type: 48 }, "currentSetpoint": #{ id: 299, type: 41 }, "reportLocalTemperature": #{ id: 301, type: 41 }, "flowMeterConfig": #{ id: 576, type: 72 }, "coldLoadPickupStatus": #{ id: 643, type: 32 } }, #{ manufacturer_code: 4508 }),
        identify(),
        thermostat(#{ local_temperature: #{  }, setpoints: #{ values: #{ "occupiedHeatingSetpoint": #{ "min": 7, "max": 30, "step": 0.5 } } }, system_mode: #{ values: ["off", "heat"], configure: #{ reporting: false } }, pi_heating_demand: #{ values: 5, dont_map_pi_heating_demand: true, configure: #{ reporting: false } } }),
        thermostat_ui(#{ reporting: false }),
        temperature(),
        electricity_meter(#{ cluster: "metering", configure_reporting: false, power: false }),
    ],

    configure: [
        zcl::read("hvacThermostat", ["localTemp", "occupiedHeatingSetpoint", "systemMode", "pIHeatingDemand"], #{ endpoint: 1 }),
        zcl::read("hvacUserInterfaceCfg", ["keypadLockout", "tempDisplayMode"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["rmsVoltage", "rmsCurrent"], #{ endpoint: 1 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 1 }),
        zcl::read("seMetering", ["currentSummDelivered"], #{ endpoint: 1 }),
        zcl::read("manuSpecificSinope", ["outdoorTempToDisplay", "outdoorTempToDisplayTimeout", "secondScreenBehavior"], #{ manufacturer_code: 0x119c, endpoint: 1 }),
    ],
});
