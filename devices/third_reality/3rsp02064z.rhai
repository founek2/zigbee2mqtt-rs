// Third Reality 3RSP02064Z — Smart Plug Gen3
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RSP02064Z").

device(#{
    zigbee_model: ["3RSP02064Z", "3RSPU01080Z", "3RSPE02065Z", "3RSP0186Z", "3RSPJ0187Z"],
    model: "3RSP02064Z",
    vendor: "Third Reality",
    description: "Smart Plug Gen3",
    white_label: [
        #{ vendor: "Third Reality", model: "3RSPU01080Z", description: "Smart Plug UZ1", fingerprint: [#{ model_id: "3RSPU01080Z" }] },
        #{ vendor: "Third Reality", model: "3RSPE02065Z", description: "Smart Plug E3", fingerprint: [#{ model_id: "3RSPE02065Z" }] },
        #{ vendor: "Third Reality", model: "3RSP0186Z", description: " Smart Plug C1", fingerprint: [#{ model_id: "3RSP0186Z" }] },
        #{ vendor: "Third Reality", model: "3RSPJ0187Z", description: "Smart Plug J1", fingerprint: [#{ model_id: "3RSPJ0187Z" }] },
    ],
    ota: true,

    extend: [
        on_off(),
        electricity_meter(#{ ac_frequency: true, power_factor: true }),
        custom_cluster("3rPlugGen3Specialcluster", 65283, #{ "resetTotalEnergy": #{ id: 0, type: 32 }, "countdownToTurnOff": #{ id: 1, type: 33 }, "countdownToTurnOn": #{ id: 2, type: 33 }, "allowBind": #{ id: 32, type: 32 }, "powerRiseThreshold": #{ id: 64, type: 33 }, "powerDropThreshold": #{ id: 65, type: 33 }, "meteringOnlyMode": #{ id: 80, type: 32 } }, #{ manufacturer_code: 5127 }),
        custom_cluster("genBasic", 0, #{ "ledBrightness": #{ id: 65281, type: 32, manufacturer_code: 5127 } }),
        numeric(#{ name: "led_brightness", unit: "%", value_min: 0, value_max: 100, cluster: "genBasic", attribute: "ledBrightness", description: "Set the brightness of LED", access: "ALL" }),
        enum_lookup(#{ name: "reset_total_energy", lookup: [["Reset", 1]], cluster: "3rPlugGen3Specialcluster", attribute: "resetTotalEnergy", description: "Reset the sum of consumed energy", access: "ALL" }),
        binary(#{ name: "metering_only_mode", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "3rPlugGen3Specialcluster", attribute: "meteringOnlyMode", description: "When enabled, the device enters metering-only mode and the relay is forced to stay ON.", access: "ALL" }),
        numeric(#{ name: "countdown_to_turn_off", unit: "s", value_min: 0, value_max: 65535, cluster: "3rPlugGen3Specialcluster", attribute: "countdownToTurnOff", description: "(ON-OFF)", access: "ALL" }),
        numeric(#{ name: "countdown_to_turn_on", unit: "s", value_min: 0, value_max: 65535, cluster: "3rPlugGen3Specialcluster", attribute: "countdownToTurnOn", description: "(OFF-ON)", access: "ALL" }),
        numeric(#{ name: "power_rise_threshold", unit: "w", value_min: 1, value_max: 3200, cluster: "3rPlugGen3Specialcluster", attribute: "powerRiseThreshold", description: "Reports sudden power changes. Power rise and fall alerts can be enabled separately. Threshold adjustable.", access: "ALL" }),
        numeric(#{ name: "power_drop_threshold", unit: "w", value_min: 1, value_max: 3200, cluster: "3rPlugGen3Specialcluster", attribute: "powerDropThreshold", description: "Reports sudden power changes. Power rise and drop alerts can be enabled separately. Threshold adjustable.", access: "ALL" }),
    ],
});
