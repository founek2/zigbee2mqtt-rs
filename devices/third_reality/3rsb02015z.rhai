// Third Reality 3RSB02015Z — Third Reality Blind Gen2
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RSB02015Z").

device(#{
    zigbee_model: ["3RSB02015Z"],
    model: "3RSB02015Z",
    vendor: "Third Reality",
    description: "Third Reality Blind Gen2",
    ota: true,

    extend: [
        battery(),
        window_covering(#{ controls: ["lift"] }),
        commands_window_covering(#{ commands: ["open", "close", "stop"] }),
        custom_cluster("3rSmartBlindGen2SpecialCluster", 65521, #{ "infraredEnable": #{ id: 0, type: 32, manufacturer_code: 4659 }, "compensationSpeed": #{ id: 1, type: 40, manufacturer_code: 4659 }, "limitPosition": #{ id: 2, type: 33, manufacturer_code: 4659 }, "totalCycleTimes": #{ id: 3, type: 33, manufacturer_code: 4659 }, "lastRemainingBatteryPercentage": #{ id: 4, type: 32, manufacturer_code: 4659 } }, #{ manufacturer_code: 4659 }),
        binary(#{ name: "ir_remote", value_on: ["ON", 0], value_off: ["OFF", 1], cluster: "3rSmartBlindGen2SpecialCluster", attribute: "infraredEnable", description: "IR Remote Function Enable/Disable" }),
        numeric(#{ name: "bottom_balance_adjustment", value_min: -100, value_max: 100, cluster: "3rSmartBlindGen2SpecialCluster", attribute: "compensationSpeed", description: "Adjusts the left-right balance of the shade's bottom bar(turns -100 ~ 100).", access: "ALL" }),
        numeric(#{ name: "preset_bottom_position", value_min: 50, value_max: 4100, cluster: "3rSmartBlindGen2SpecialCluster", attribute: "limitPosition", description: "Preset the bottom limit position of the blind", access: "ALL" }),
        numeric(#{ name: "estimated_usable_curtain_cycles", value_min: 200, value_max: 334, cluster: "3rSmartBlindGen2SpecialCluster", attribute: "totalCycleTimes", description: "Indicates the estimated number of remaining curtain cycles, used to gauge the battery charge level(based on battery level).", access: "ALL" }),
        numeric(#{ name: "battery_level_at_last_power_off", value_min: 0, value_max: 100, cluster: "3rSmartBlindGen2SpecialCluster", attribute: "lastRemainingBatteryPercentage", description: "Stores the battery level recorded at the moment of the last power-off, used to help estimate the current battery capacity.", access: "STATE_GET" }),
    ],
});
