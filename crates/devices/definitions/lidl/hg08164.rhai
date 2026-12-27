// Lidl HG08164 — Silvercrest smart button
// Port of the zigbee-herdsman-converters definition (src/devices/lidl.ts, "HG08164").

device(#{
    fingerprint: [
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_rco1yzb1" },
    ],
    model: "HG08164",
    vendor: "Lidl",
    description: "Silvercrest smart button",

    exposes: [
        e::action(["on", "off", "brightness_stop", "brightness_step_up", "brightness_step_down", "single", "double"]),
        e::battery(),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_step(), fz::command_stop(), fz::battery(), tuya::fz_on_off_action()],

    extend: [
        custom_cluster("genOnOff", 6, #{ "tuyaBacklightSwitch": #{ id: 20480, type: 48, write: true, max: 255 }, "tuyaBacklightMode": #{ id: 32769, type: 48, write: true, max: 255 }, "moesStartUpOnOff": #{ id: 32770, type: 48, write: true, max: 255 }, "tuyaOperationMode": #{ id: 32772, type: 48, write: true, max: 255 } }, #{ commands: #{ "tuyaCountdown": #{ id: 240, parameters: [#{ "name": "data", "type": 1008 }] }, "tuyaAction2": #{ id: 252, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "tuyaAction": #{ id: 253, parameters: [#{ "name": "value", "type": 32, "max": 255 }, #{ "name": "data", "type": 1008 }] } } }),
    ],

    configure: [
        zcl::read("genBasic", [0x0004, 0x000, 0x0001, 0x0005, 0x0007, 0xfffe], #{ endpoint: 1 }),
        zcl::read("genOnOff", ["tuyaOperationMode"], #{ endpoint: 1 }),
        zcl::optional(zcl::read("57345", [0xd011], #{ endpoint: 1 })),
        zcl::read("genPowerCfg", ["batteryVoltage", "batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
    ],
});
