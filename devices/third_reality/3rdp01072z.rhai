// Third Reality 3RDP01072Z — Smart Dual Plug ZP1
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RDP01072Z").

device(#{
    zigbee_model: ["3RDP01072Z", "3RWP01073Z"],
    model: "3RDP01072Z",
    vendor: "Third Reality",
    description: "Smart Dual Plug ZP1",
    white_label: [
        #{ vendor: "Third Reality", model: "3RWP01073Z", description: "Smart Wall Plug ZW1", fingerprint: [#{ model_id: "3RWP01073Z" }] },
    ],
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2]] }),
        on_off(#{ endpoint_names: ["1"], description: "On/off state of the switch left/bottom" }),
        electricity_meter(#{ ac_frequency: true, power_factor: true, endpoint_names: ["1"], energy: #{ divisor: 1000, multiplier: 1 } }),
        on_off(#{ endpoint_names: ["2"], description: "On/off state of the switch right/top" }),
        electricity_meter(#{ ac_frequency: true, power_factor: true, endpoint_names: ["2"], energy: #{ divisor: 1000, multiplier: 1 } }),
        custom_cluster("3rDualPlugSpecialcluster", 65283, #{ "resetTotalEnergy": #{ id: 0, type: 32 }, "countdownToTurnOff": #{ id: 1, type: 33 }, "countdownToTurnOn": #{ id: 2, type: 33 }, "meteringOnlyMode": #{ id: 80, type: 32 } }, #{ manufacturer_code: 5127 }),
        custom_cluster("genBasic", 0, #{ "redLedBrightness": #{ id: 65281, type: 32 } }),
        enum_lookup(#{ endpoint_name: "1", name: "reset_total_energy", lookup: [["Reset", 1]], cluster: "3rDualPlugSpecialcluster", attribute: "resetTotalEnergy", description: "Reset the sum of consumed energy", access: "ALL" }),
        binary(#{ endpoint_name: "1", name: "metering_only_mode", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "3rDualPlugSpecialcluster", attribute: "meteringOnlyMode", description: "When enabled, the device enters metering-only mode and the relay is forced to stay ON.", access: "ALL" }),
        numeric(#{ name: "countdown_time_on_to_off", endpoint_names: ["1"], unit: "s", value_min: 0, value_max: 60000, cluster: "3rDualPlugSpecialcluster", attribute: "countdownToTurnOff", description: "(ON-OFF)", access: "ALL" }),
        numeric(#{ name: "countdown_time_off_to_on", endpoint_names: ["1"], unit: "s", value_min: 0, value_max: 60000, cluster: "3rDualPlugSpecialcluster", attribute: "countdownToTurnOn", description: "(OFF-ON)", access: "ALL" }),
        enum_lookup(#{ endpoint_name: "2", name: "reset_total_energy", lookup: [["Reset", 1]], cluster: "3rDualPlugSpecialcluster", attribute: "resetTotalEnergy", description: "Reset the sum of consumed energy", access: "ALL" }),
        binary(#{ endpoint_name: "2", name: "metering_only_mode", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "3rDualPlugSpecialcluster", attribute: "meteringOnlyMode", description: "When enabled, the device enters metering-only mode and the relay is forced to stay ON.", access: "ALL" }),
        numeric(#{ name: "countdown_time_on_to_off", endpoint_names: ["2"], unit: "s", value_min: 0, value_max: 60000, cluster: "3rDualPlugSpecialcluster", attribute: "countdownToTurnOff", description: "(ON-OFF)", access: "ALL" }),
        numeric(#{ name: "countdown_time_off_to_on", endpoint_names: ["2"], unit: "s", value_min: 0, value_max: 60000, cluster: "3rDualPlugSpecialcluster", attribute: "countdownToTurnOn", description: "(OFF-ON)", access: "ALL" }),
        numeric(#{ name: "red_led_brightness", unit: "%", value_min: 0, value_max: 100, cluster: "genBasic", attribute: "redLedBrightness", description: "Set red led brightness", access: "ALL" }),
    ],
});
