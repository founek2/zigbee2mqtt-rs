// QA QAT42Z3 — 3 channel scene switch
// Port of the zigbee-herdsman-converters definition (src/devices/qa.ts, "QAT42Z3").

device(#{
    fingerprint: [
        #{ model_id: "TS0726", manufacturer_name: "_TZ3000_kt6xxa4o" },
    ],
    model: "QAT42Z3",
    vendor: "QA",
    description: "3 channel scene switch",
    multi_endpoint: true,

    extend: [
        tuya::base(),
        custom_cluster("genOnOff", 6, #{ "tuyaBacklightSwitch": #{ id: 20480, type: 48 }, "tuyaBacklightMode": #{ id: 32769, type: 48 }, "moesStartUpOnOff": #{ id: 32770, type: 48 }, "tuyaOperationMode": #{ id: 32772, type: 48 } }, #{ commands: #{ "tuyaCountdown": #{ id: 240, parameters: [#{ "name": "data", "type": 1008 }] }, "tuyaAction2": #{ id: 252, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "tuyaAction": #{ id: 253, parameters: [#{ "name": "value", "type": 32, "max": 255 }, #{ "name": "data", "type": 1008 }] } } }),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3]] }),
        tuya::on_off(#{ endpoints: ["l1", "l2", "l3"], power_on_behavior2: true, backlight_mode_off_on: true }),
        action_enum_lookup(#{ cluster: "genOnOff", commands: ["commandTuyaAction"], attribute: "value", action_lookup: [["button", 0]], button_lookup: [["1_up", 4], ["1_down", 1], ["2_up", 5], ["2_down", 2], ["3_up", 6], ["3_down", 3]] }),
    ],
});
