// NodOn IRB-4-1-00 — IR Blaster
// Port of the zigbee-herdsman-converters definition (src/devices/nodon.ts, "IRB-4-1-00").

device(#{
    zigbee_model: ["IRB-4-1-00"],
    model: "IRB-4-1-00",
    vendor: "NodOn",
    description: "IR Blaster",
    version: "0.0.1",
    ota: true,
    endpoints: #{ "default": 1 },

    exposes: [
        e::numeric("irb_holder_temperature_calibration", access::ALL).with_label("IBH temperature offset").with_unit("°C").with_description("Extra temperature offset applied on top of localTemperatureCalibration when the IBH-1-1-00 holder accessory is physically connected to this device.").with_value_min(-10).with_value_max(10).with_value_step(0.1),
    ],

    from_zigbee: [
        fz::fan(),
        #{ cluster: "nodonIrExtender", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            if msg.data.irbHolderTemperatureCalibration == () { return; }
            #{ irb_holder_temperature_calibration: msg.data.irbHolderTemperatureCalibration / 10.0 }
        } },
    ],
    to_zigbee: [
        #{ key: ["irb_holder_temperature_calibration"],
            convert_set: |key, value, meta| #{
                actions: [zcl::write("nodonIrExtender", [["irbHolderTemperatureCalibration", math_round(js_number(value) * 10)]], #{ manufacturer_code: 4747 })],
                state: #{ irb_holder_temperature_calibration: value },
            },
            convert_get: |key, meta| [zcl::read("nodonIrExtender", ["irbHolderTemperatureCalibration"], #{ manufacturer_code: 4747 })] },
    ],

    extend: [
        identify(),
        humidity(),
        thermostat(#{
            local_temperature: #{ values: #{ description: "Current temperature measured on the device" } },
            local_temperature_calibration: #{ values: true },
            setpoints: #{ values: [["occupiedHeatingSetpoint", #{ min: 16, max: 30, step: 0.5 }], ["occupiedCoolingSetpoint", #{ min: 18, max: 30, step: 0.5 }]] },
            system_mode: #{ values: ["off", "heat", "cool", "auto", "dry", "fan_only"] },
            fan_mode: ["off", "low", "medium", "high", "auto"],
            ac_louver_position: #{ values: ["fully_open", "fully_closed", "half_open", "quarter_open", "three_quarters_open"] },
        }),
        custom_cluster("nodonIrExtender", 64642, #{ "irbHolderTemperatureCalibration": #{ id: 32769, type: 41, manufacturer_code: 4747, write: true } }, #{ manufacturer_code: 4747, commands: #{ "sendRemoteControlCommand": #{ id: 240, parameters: [#{ "name": "deviceNumber", "type": 32 }, #{ "name": "storageLocation", "type": 32 }] }, "learnRemoteControlCode": #{ id: 241, parameters: [#{ "name": "deviceNumber", "type": 32 }, #{ "name": "storageLocation", "type": 32 }] } }, commands_response: #{ "learnRemoteControlCodeResponse": #{ id: 242, parameters: [#{ "name": "deviceNumber", "type": 32 }, #{ "name": "storageLocation", "type": 32 }, #{ "name": "resultStatus", "type": 32 }] } } }),
    ],
});
