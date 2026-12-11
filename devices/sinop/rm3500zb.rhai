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
        e::water_leak(),
        e::temperature(),
    ],

    from_zigbee: [local::fz_water_leak(), local::fz_sinope(), fz::temperature()],
    to_zigbee: [local::tz_low_water_temp_protection()],

    extend: [
        custom_cluster("manuSpecificSinope", 65281, #{ "keypadLockout": #{ id: 2, type: 48 }, "firmwareVersion": #{ id: 4, type: 66 }, "outdoorTempToDisplay": #{ id: 16, type: 41 }, "outdoorTempToDisplayTimeout": #{ id: 17, type: 33 }, "secondScreenBehavior": #{ id: 18, type: 48 }, "currentTimeToDisplay": #{ id: 32, type: 35 }, "ledIntensityOn": #{ id: 82, type: 32 }, "ledIntensityOff": #{ id: 83, type: 32 }, "ledColorOn": #{ id: 80, type: 34 }, "ledColorOff": #{ id: 81, type: 34 }, "onLedIntensity": #{ id: 82, type: 32 }, "offLedIntensity": #{ id: 83, type: 32 }, "actionReport": #{ id: 84, type: 48 }, "minimumBrightness": #{ id: 85, type: 33 }, "connectedLoadRM": #{ id: 96, type: 33 }, "currentLoad": #{ id: 112, type: 24 }, "ecoMode": #{ id: 113, type: 40 }, "ecoMode1": #{ id: 114, type: 32 }, "ecoMode2": #{ id: 115, type: 32 }, "unknown": #{ id: 117, type: 27 }, "drConfigWaterTempMin": #{ id: 118, type: 32 }, "drConfigWaterTempTime": #{ id: 119, type: 32 }, "drWTTimeOn": #{ id: 120, type: 33 }, "unknown1": #{ id: 128, type: 35 }, "dimmerTimmer": #{ id: 160, type: 35 }, "unknown2": #{ id: 256, type: 32 }, "floorControlMode": #{ id: 261, type: 48 }, "auxOutputMode": #{ id: 262, type: 48 }, "floorTemperature": #{ id: 263, type: 41 }, "ambiantMaxHeatSetpointLimit": #{ id: 264, type: 41 }, "floorMinHeatSetpointLimit": #{ id: 265, type: 41 }, "floorMaxHeatSetpointLimit": #{ id: 266, type: 41 }, "temperatureSensor": #{ id: 267, type: 48 }, "floorLimitStatus": #{ id: 268, type: 48 }, "roomTemperature": #{ id: 269, type: 41 }, "timeFormatToDisplay": #{ id: 276, type: 48 }, "GFCiStatus": #{ id: 277, type: 48 }, "auxConnectedLoad": #{ id: 280, type: 33 }, "connectedLoad": #{ id: 281, type: 33 }, "pumpProtection": #{ id: 296, type: 32 }, "unknown3": #{ id: 298, type: 48 }, "currentSetpoint": #{ id: 299, type: 41 }, "reportLocalTemperature": #{ id: 301, type: 41 }, "flowMeterConfig": #{ id: 576, type: 72 }, "coldLoadPickupStatus": #{ id: 643, type: 32 } }, #{ manufacturer_code: 4508 }),
        on_off(#{ power_on_behavior: false }),
        electricity_meter(#{ energy: #{ divisor: 1000, multiplier: 1 } }),
    ],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("ssIasZone", #{ endpoint: 1 }),
        zcl::bind("manuSpecificSinope", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 60, 60, 0, #{ endpoint: 1 }),
        zcl::report("ssIasZone", "zoneStatus", 1, 3600, 1, #{ endpoint: 1 }),
    ],
});
