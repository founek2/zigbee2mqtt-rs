// Sinopé VA4220ZB — Sedna smart water valve
// Port of the zigbee-herdsman-converters definition (src/devices/sinope.ts, "VA4220ZB").

device(#{
    zigbee_model: ["VA4220ZB"],
    model: "VA4220ZB",
    vendor: "Sinopé",
    description: "Sedna smart water valve",

    exposes: [
        e::binary("state", access::ALL, "OPEN", "CLOSE").with_description("Valve state if open or closed"),
        e::numeric("position", access::ALL).with_description("Position of the valve").with_value_min(0).with_value_max(100),
        e::battery_low(),
        e::battery(),
        e::battery_voltage(),
    ],

    from_zigbee: [fz::cover_position_via_brightness(), fz::cover_state_via_onoff(), fz::battery(#{ voltage_to_percentage: #{ min: 5400, max: 6800 } }), fz::metering()],
    to_zigbee: [tz::cover_via_brightness()],

    extend: [
        custom_cluster("manuSpecificSinope", 65281, #{ "keypadLockout": #{ id: 2, type: 48 }, "firmwareVersion": #{ id: 4, type: 66 }, "outdoorTempToDisplay": #{ id: 16, type: 41 }, "outdoorTempToDisplayTimeout": #{ id: 17, type: 33 }, "secondScreenBehavior": #{ id: 18, type: 48 }, "currentTimeToDisplay": #{ id: 32, type: 35 }, "ledIntensityOn": #{ id: 82, type: 32 }, "ledIntensityOff": #{ id: 83, type: 32 }, "ledColorOn": #{ id: 80, type: 34 }, "ledColorOff": #{ id: 81, type: 34 }, "onLedIntensity": #{ id: 82, type: 32 }, "offLedIntensity": #{ id: 83, type: 32 }, "actionReport": #{ id: 84, type: 48 }, "minimumBrightness": #{ id: 85, type: 33 }, "connectedLoadRM": #{ id: 96, type: 33 }, "currentLoad": #{ id: 112, type: 24 }, "ecoMode": #{ id: 113, type: 40 }, "ecoMode1": #{ id: 114, type: 32 }, "ecoMode2": #{ id: 115, type: 32 }, "unknown": #{ id: 117, type: 27 }, "drConfigWaterTempMin": #{ id: 118, type: 32 }, "drConfigWaterTempTime": #{ id: 119, type: 32 }, "drWTTimeOn": #{ id: 120, type: 33 }, "unknown1": #{ id: 128, type: 35 }, "dimmerTimmer": #{ id: 160, type: 35 }, "unknown2": #{ id: 256, type: 32 }, "floorControlMode": #{ id: 261, type: 48 }, "auxOutputMode": #{ id: 262, type: 48 }, "floorTemperature": #{ id: 263, type: 41 }, "ambiantMaxHeatSetpointLimit": #{ id: 264, type: 41 }, "floorMinHeatSetpointLimit": #{ id: 265, type: 41 }, "floorMaxHeatSetpointLimit": #{ id: 266, type: 41 }, "temperatureSensor": #{ id: 267, type: 48 }, "floorLimitStatus": #{ id: 268, type: 48 }, "roomTemperature": #{ id: 269, type: 41 }, "timeFormatToDisplay": #{ id: 276, type: 48 }, "GFCiStatus": #{ id: 277, type: 48 }, "auxConnectedLoad": #{ id: 280, type: 33 }, "connectedLoad": #{ id: 281, type: 33 }, "pumpProtection": #{ id: 296, type: 32 }, "unknown3": #{ id: 298, type: 48 }, "currentSetpoint": #{ id: 299, type: 41 }, "reportLocalTemperature": #{ id: 301, type: 41 }, "flowMeterConfig": #{ id: 576, type: 72 }, "coldLoadPickupStatus": #{ id: 643, type: 32 } }, #{ manufacturer_code: 4508 }),
    ],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genGroups", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("ssIasZone", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::bind("manuSpecificSinope", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("genLevelCtrl", "currentLevel", 1, 3600, 1, #{ endpoint: 1 }),
        zcl::attempt([
            zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
            zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        ]),
        zcl::attempt([
            zcl::report("genPowerCfg", "batteryAlarmState", 3600, 65000, 0, #{ endpoint: 1 }),
            zcl::read("genPowerCfg", ["batteryAlarmState"], #{ endpoint: 1 }),
        ]),
    ],
});
