// Sinopé SP2600ZB — Zigbee smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/sinope.ts, "SP2600ZB").

device(#{
    zigbee_model: ["SP2600ZB"],
    model: "SP2600ZB",
    vendor: "Sinopé",
    description: "Zigbee smart plug",

    extend: [
        custom_cluster("manuSpecificSinope", 65281, #{ "keypadLockout": #{ id: 2, type: 48, manufacturer_code: 4508 }, "firmwareVersion": #{ id: 4, type: 66, manufacturer_code: 4508 }, "outdoorTempToDisplay": #{ id: 16, type: 41, manufacturer_code: 4508 }, "outdoorTempToDisplayTimeout": #{ id: 17, type: 33, manufacturer_code: 4508 }, "secondScreenBehavior": #{ id: 18, type: 48, manufacturer_code: 4508 }, "currentTimeToDisplay": #{ id: 32, type: 35, manufacturer_code: 4508 }, "ledIntensityOn": #{ id: 82, type: 32, manufacturer_code: 4508 }, "ledIntensityOff": #{ id: 83, type: 32, manufacturer_code: 4508 }, "ledColorOn": #{ id: 80, type: 34, manufacturer_code: 4508 }, "ledColorOff": #{ id: 81, type: 34, manufacturer_code: 4508 }, "onLedIntensity": #{ id: 82, type: 32, manufacturer_code: 4508 }, "offLedIntensity": #{ id: 83, type: 32, manufacturer_code: 4508 }, "actionReport": #{ id: 84, type: 48, manufacturer_code: 4508 }, "minimumBrightness": #{ id: 85, type: 33, manufacturer_code: 4508 }, "connectedLoadRM": #{ id: 96, type: 33, manufacturer_code: 4508 }, "currentLoad": #{ id: 112, type: 24, manufacturer_code: 4508 }, "ecoMode": #{ id: 113, type: 40, manufacturer_code: 4508 }, "ecoMode1": #{ id: 114, type: 32, manufacturer_code: 4508 }, "ecoMode2": #{ id: 115, type: 32, manufacturer_code: 4508 }, "unknown": #{ id: 117, type: 27, manufacturer_code: 4508 }, "drConfigWaterTempMin": #{ id: 118, type: 32, manufacturer_code: 4508 }, "drConfigWaterTempTime": #{ id: 119, type: 32, manufacturer_code: 4508 }, "drWTTimeOn": #{ id: 120, type: 33, manufacturer_code: 4508 }, "unknown1": #{ id: 128, type: 35, manufacturer_code: 4508 }, "dimmerTimmer": #{ id: 160, type: 35, manufacturer_code: 4508 }, "unknown2": #{ id: 256, type: 32, manufacturer_code: 4508 }, "floorControlMode": #{ id: 261, type: 48, manufacturer_code: 4508 }, "auxOutputMode": #{ id: 262, type: 48, manufacturer_code: 4508 }, "floorTemperature": #{ id: 263, type: 41, manufacturer_code: 4508 }, "ambiantMaxHeatSetpointLimit": #{ id: 264, type: 41, manufacturer_code: 4508 }, "floorMinHeatSetpointLimit": #{ id: 265, type: 41, manufacturer_code: 4508 }, "floorMaxHeatSetpointLimit": #{ id: 266, type: 41, manufacturer_code: 4508 }, "temperatureSensor": #{ id: 267, type: 48, manufacturer_code: 4508 }, "floorLimitStatus": #{ id: 268, type: 48, manufacturer_code: 4508 }, "roomTemperature": #{ id: 269, type: 41, manufacturer_code: 4508 }, "timeFormatToDisplay": #{ id: 276, type: 48, manufacturer_code: 4508 }, "GFCiStatus": #{ id: 277, type: 48, manufacturer_code: 4508 }, "auxConnectedLoad": #{ id: 280, type: 33, manufacturer_code: 4508 }, "connectedLoad": #{ id: 281, type: 33, manufacturer_code: 4508 }, "pumpProtection": #{ id: 296, type: 32, manufacturer_code: 4508 }, "unknown3": #{ id: 298, type: 48, manufacturer_code: 4508 }, "currentSetpoint": #{ id: 299, type: 41, manufacturer_code: 4508 }, "reportLocalTemperature": #{ id: 301, type: 41, manufacturer_code: 4508 }, "flowMeterConfig": #{ id: 576, type: 72, manufacturer_code: 4508 }, "coldLoadPickupStatus": #{ id: 643, type: 32, manufacturer_code: 4508 } }, #{ manufacturer_code: 4508 }),
        on_off(),
        electricity_meter(#{ energy: #{ divisor: 1000, multiplier: 1 } }),
    ],

    configure: [
        zcl::bind("manuSpecificSinope", #{ endpoint: 1 }),
    ],
});
