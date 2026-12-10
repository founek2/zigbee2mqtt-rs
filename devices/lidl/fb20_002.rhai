// Lidl FB20-002 — Livarno Lux switch and dimming light remote control
// Port of the zigbee-herdsman-converters definition (src/devices/lidl.ts, "FB20-002").

device(#{
    fingerprint: [
        #{ model_id: "TS1001", manufacturer_name: "_TYZB01_bngwdjsr" },
    ],
    model: "FB20-002",
    vendor: "Lidl",
    description: "Livarno Lux switch and dimming light remote control",

    exposes: [
        e::action(["on", "off", "brightness_stop", "brightness_step_up", "brightness_step_down", "brightness_move_up", "brightness_move_down"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_step(), fz::command_move(), fz::command_stop(), #{ cluster: "genOnOff", types: ["commandTuyaAction"], convert: |msg, meta| #{ action: "on" } }],

    extend: [
        custom_cluster("genOnOff", 6, #{ "tuyaBacklightSwitch": #{ id: 20480, type: 48 }, "tuyaBacklightMode": #{ id: 32769, type: 48 }, "moesStartUpOnOff": #{ id: 32770, type: 48 }, "tuyaOperationMode": #{ id: 32772, type: 48 } }, #{ commands: #{ "tuyaCountdown": #{ id: 240, parameters: [#{ "name": "data", "type": 1008 }] }, "tuyaAction2": #{ id: 252, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "tuyaAction": #{ id: 253, parameters: [#{ "name": "value", "type": 32, "max": 255 }, #{ "name": "data", "type": 1008 }] } } }),
    ],
});
