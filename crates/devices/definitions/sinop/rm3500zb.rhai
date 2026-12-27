// Sinopé RM3500ZB — Calypso smart water heater controller
// Port of the zigbee-herdsman-converters definition (src/devices/sinope.ts, "RM3500ZB").

import "local";

device(#{
    zigbee_model: ["RM3500ZB"],
    model: "RM3500ZB",
    vendor: "Sinopé",
    description: "Calypso smart water heater controller",

    exposes: [
        e::numeric("low_water_temp_protection", access::ALL).with_unit("°C").with_description("Temperature at which water heating will resume automatically (default: 45°C)").with_value_min(0).with_value_max(65).with_value_step(1),
        e::enum_("keypad_lockout", access::ALL, ["unlock", "lock"]).with_description("Enables or disables the physical button"),
        e::water_leak(),
        e::temperature(),
    ],

    from_zigbee: [local::fz_water_leak(), local::fz_sinope(), fz::temperature()],
    to_zigbee: [local::tz_low_water_temp_protection(), local::tz_keypad_lockout()],

    extend: [
        custom_cluster("manuSpecificSinope", 65281, #{ "keypadLockout": #{ id: 2, type: 48, write: true, max: 255 }, "firmwareVersion": #{ id: 4, type: 66, write: true }, "outdoorTempToDisplay": #{ id: 16, type: 41, write: true, max: 65535 }, "outdoorTempToDisplayTimeout": #{ id: 17, type: 33, write: true, max: 65535 }, "secondScreenBehavior": #{ id: 18, type: 48, write: true, max: 255 }, "currentTimeToDisplay": #{ id: 32, type: 35, write: true, max: 4294967295 }, "ledIntensityOn": #{ id: 82, type: 32, write: true, max: 255 }, "ledIntensityOff": #{ id: 83, type: 32, write: true, max: 255 }, "ledColorOn": #{ id: 80, type: 34, write: true, max: 16777215 }, "ledColorOff": #{ id: 81, type: 34, write: true, max: 16777215 }, "onLedIntensity": #{ id: 82, type: 32, write: true, max: 255 }, "offLedIntensity": #{ id: 83, type: 32, write: true, max: 255 }, "actionReport": #{ id: 84, type: 48, write: true, max: 255 }, "minimumBrightness": #{ id: 85, type: 33, write: true, max: 65535 }, "connectedLoadRM": #{ id: 96, type: 33, write: true, max: 65535 }, "currentLoad": #{ id: 112, type: 24, write: true }, "ecoMode": #{ id: 113, type: 40, write: true, min: -128, max: 127, "default": -128 }, "ecoMode1": #{ id: 114, type: 32, write: true, max: 255, "default": 255 }, "ecoMode2": #{ id: 115, type: 32, write: true, max: 255, "default": 255 }, "unknown": #{ id: 117, type: 27, write: true, max: 4294967295 }, "drConfigWaterTempMin": #{ id: 118, type: 32, write: true, max: 255 }, "drConfigWaterTempTime": #{ id: 119, type: 32, write: true, max: 255, "default": 2 }, "drWTTimeOn": #{ id: 120, type: 33, write: true, max: 65535 }, "unknown1": #{ id: 128, type: 35, max: 4294967295 }, "dimmerTimmer": #{ id: 160, type: 35, write: true, max: 4294967295 }, "unknown2": #{ id: 256, type: 32, max: 255 }, "floorControlMode": #{ id: 261, type: 48, write: true, max: 255 }, "auxOutputMode": #{ id: 262, type: 48, write: true, max: 255 }, "floorTemperature": #{ id: 263, type: 41, write: true, max: 65535 }, "ambiantMaxHeatSetpointLimit": #{ id: 264, type: 41, write: true, max: 65535 }, "floorMinHeatSetpointLimit": #{ id: 265, type: 41, write: true, max: 65535 }, "floorMaxHeatSetpointLimit": #{ id: 266, type: 41, write: true, max: 65535 }, "temperatureSensor": #{ id: 267, type: 48, write: true, max: 255 }, "floorLimitStatus": #{ id: 268, type: 48, write: true, max: 255 }, "roomTemperature": #{ id: 269, type: 41, write: true, max: 65535 }, "timeFormatToDisplay": #{ id: 276, type: 48, write: true, max: 255 }, "GFCiStatus": #{ id: 277, type: 48, write: true, max: 255 }, "auxConnectedLoad": #{ id: 280, type: 33, write: true, max: 255 }, "connectedLoad": #{ id: 281, type: 33, write: true, max: 65535 }, "pumpProtection": #{ id: 296, type: 32, write: true, max: 255 }, "unknown3": #{ id: 298, type: 48, write: true, max: 255, "default": 60 }, "currentSetpoint": #{ id: 299, type: 41, write: true, max: 65535 }, "reportLocalTemperature": #{ id: 301, type: 41, write: true, min: -32768, max: 32767 }, "flowMeterConfig": #{ id: 576, type: 72, write: true }, "coldLoadPickupStatus": #{ id: 643, type: 32, write: true, max: 255 } }, #{ manufacturer_code: 4508 }),
        on_off(#{ power_on_behavior: false }),
        electricity_meter(#{ energy: #{ divisor: 1000, multiplier: 1 } }),
    ],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("ssIasZone", #{ endpoint: 1 }),
        zcl::bind("manuSpecificSinope", #{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1, min: 60, max: 60, change: 0 }),
        zcl::report("ssIasZone", "zoneStatus", 1, 3600, 1, #{ endpoint: 1 }),
        zcl::report("manuSpecificSinope", "keypadLockout", 1, 3600, 1, #{ endpoint: 1 }),
        zcl::read("manuSpecificSinope", ["keypadLockout", "drConfigWaterTempMin"], #{ endpoint: 1 }),
    ],
});
