// Sinopé HP6000ZB — Mini-split air conditioner interface
// Port of the zigbee-herdsman-converters definition (src/devices/sinope.ts, "HP6000ZB").

device(#{
    zigbee_model: ["HP6000ZB-GE", "HP6000ZB-HS", "HP6000ZB-MA"],
    model: "HP6000ZB",
    vendor: "Sinopé",
    description: "Mini-split air conditioner interface",

    exposes: [
        e::climate().with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_setpoint("occupied_heating_setpoint", 16, 30, 1, access::ALL).with_system_mode(["off", "heat", "cool", "dry", "fan_only"], access::ALL, "Mode of this device").with_fan_mode(["low", "medium", "high", "auto"], access::ALL, "Mode of the fan"),
        e::binary("swing_mode", access::ALL, "ON", "OFF").with_description("Vertical Swing"),
        e::binary("display_led", access::ALL, "ON", "OFF").with_description("Display LED"),
    ],

    from_zigbee: [fz::fan(), #{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| { let d = msg.data; let result = #{}; if d.localTemp != () { result.local_temperature = js_parse_float(to_fixed(d.localTemp / 100.0, 1)); } if d.systemMode != () { let mode = switch d.systemMode { 0 => "off", 3 => "cool", 4 => "heat", 6 => "fan_only", 8 => "dry" }; if mode != () { result.system_mode = mode; } } if d.occupiedHeatingSetpoint != () || d.occupiedCoolingSetpoint != () { let v = if js_truthy(d.occupiedHeatingSetpoint) { d.occupiedHeatingSetpoint } else { d.occupiedCoolingSetpoint }; result.occupied_heating_setpoint = js_parse_float(to_fixed(js_number(v) / 100.0, 1)); } result } }, #{ cluster: "manuSpecificSinope", types: ["attributeReport", "readResponse"], convert: |msg, meta| { let d = msg.data; let result = #{}; if d["610"] != () { result.swing_mode = if d["610"] == 1 { "ON" } else { "OFF" }; } if d["613"] != () { result.display_led = if d["613"] == 1 { "ON" } else { "OFF" }; } if d.currentSetpoint != () { result.occupied_heating_setpoint = js_parse_float(to_fixed(d.currentSetpoint / 100.0, 1)); } result } }],
    to_zigbee: [tz::thermostat_local_temperature(), tz::thermostat_system_mode(), tz::fan_mode(), #{ key: ["occupied_heating_setpoint"], convert_set: |key, value, meta| #{ actions: [zcl::write("manuSpecificSinope", "currentSetpoint", "int16", math_round(js_number(value) * 100), #{ manufacturer_code: 0x119c })], state: #{ occupied_heating_setpoint: value } } }, #{ key: ["swing_mode"], convert_set: |key, value, meta| #{ actions: [zcl::write("manuSpecificSinope", 610, "enum8", if value == "ON" { 1 } else { 0 }, #{ manufacturer_code: 0x119c })], state: #{ swing_mode: value } } }, #{ key: ["display_led"], convert_set: |key, value, meta| #{ actions: [zcl::write("manuSpecificSinope", 613, "enum8", if value == "ON" { 1 } else { 0 }, #{ manufacturer_code: 0x119c })], state: #{ display_led: value } } }],

    extend: [
        custom_cluster("manuSpecificSinope", 65281, #{ "keypadLockout": #{ id: 2, type: 48 }, "firmwareVersion": #{ id: 4, type: 66 }, "outdoorTempToDisplay": #{ id: 16, type: 41 }, "outdoorTempToDisplayTimeout": #{ id: 17, type: 33 }, "secondScreenBehavior": #{ id: 18, type: 48 }, "currentTimeToDisplay": #{ id: 32, type: 35 }, "ledIntensityOn": #{ id: 82, type: 32 }, "ledIntensityOff": #{ id: 83, type: 32 }, "ledColorOn": #{ id: 80, type: 34 }, "ledColorOff": #{ id: 81, type: 34 }, "onLedIntensity": #{ id: 82, type: 32 }, "offLedIntensity": #{ id: 83, type: 32 }, "actionReport": #{ id: 84, type: 48 }, "minimumBrightness": #{ id: 85, type: 33 }, "connectedLoadRM": #{ id: 96, type: 33 }, "currentLoad": #{ id: 112, type: 24 }, "ecoMode": #{ id: 113, type: 40 }, "ecoMode1": #{ id: 114, type: 32 }, "ecoMode2": #{ id: 115, type: 32 }, "unknown": #{ id: 117, type: 27 }, "drConfigWaterTempMin": #{ id: 118, type: 32 }, "drConfigWaterTempTime": #{ id: 119, type: 32 }, "drWTTimeOn": #{ id: 120, type: 33 }, "unknown1": #{ id: 128, type: 35 }, "dimmerTimmer": #{ id: 160, type: 35 }, "unknown2": #{ id: 256, type: 32 }, "floorControlMode": #{ id: 261, type: 48 }, "auxOutputMode": #{ id: 262, type: 48 }, "floorTemperature": #{ id: 263, type: 41 }, "ambiantMaxHeatSetpointLimit": #{ id: 264, type: 41 }, "floorMinHeatSetpointLimit": #{ id: 265, type: 41 }, "floorMaxHeatSetpointLimit": #{ id: 266, type: 41 }, "temperatureSensor": #{ id: 267, type: 48 }, "floorLimitStatus": #{ id: 268, type: 48 }, "roomTemperature": #{ id: 269, type: 41 }, "timeFormatToDisplay": #{ id: 276, type: 48 }, "GFCiStatus": #{ id: 277, type: 48 }, "auxConnectedLoad": #{ id: 280, type: 33 }, "connectedLoad": #{ id: 281, type: 33 }, "pumpProtection": #{ id: 296, type: 32 }, "unknown3": #{ id: 298, type: 48 }, "currentSetpoint": #{ id: 299, type: 41 }, "reportLocalTemperature": #{ id: 301, type: 41 }, "flowMeterConfig": #{ id: 576, type: 72 }, "coldLoadPickupStatus": #{ id: 643, type: 32 } }, #{ manufacturer_code: 4508 }),
    ],

    configure: [
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("hvacFanCtrl", #{ endpoint: 1 }),
        zcl::bind("manuSpecificSinope", #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "systemMode", 10, 3600, (), #{ endpoint: 1 }),
        zcl::report("manuSpecificSinope", "currentSetpoint", 1, 3600, 10, #{ endpoint: 1 }),
    ],
});
