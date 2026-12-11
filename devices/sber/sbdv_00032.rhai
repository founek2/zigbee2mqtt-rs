// Sber SBDV-00032 — Smart button
// Port of the zigbee-herdsman-converters definition (src/devices/sber.ts, "SBDV-00032").

device(#{
    fingerprint: [
        #{ model_id: "TS0041A", manufacturer_name: "_TYZB01_ub7urdza" },
    ],
    model: "SBDV-00032",
    vendor: "Sber",
    description: "Smart button",

    extend: [
        custom_cluster("genOnOff", 6, #{ "tuyaBacklightSwitch": #{ id: 20480, type: 48 }, "tuyaBacklightMode": #{ id: 32769, type: 48 }, "moesStartUpOnOff": #{ id: 32770, type: 48 }, "tuyaOperationMode": #{ id: 32772, type: 48 } }, #{ commands: #{ "tuyaCountdown": #{ id: 240, parameters: [#{ "name": "data", "type": 1008 }] }, "tuyaAction2": #{ id: 252, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "tuyaAction": #{ id: 253, parameters: [#{ "name": "value", "type": 32, "max": 255 }, #{ "name": "data", "type": 1008 }] } } }),
        tuya::magic_packet(),
        tuya::on_off_action_legacy(#{ actions: ["single", "double", "hold"] }),
        battery(#{ percentage_reporting: false }),
    ],
});
