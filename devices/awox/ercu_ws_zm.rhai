// AwoX ERCU_WS_Zm — Connect-Z magnetic wall mountable light RCU
// Port of the zigbee-herdsman-converters definition (src/devices/awox.ts, "ERCU_WS_Zm").

device(#{
    zigbee_model: ["ERCU_WS_Zm"],
    model: "ERCU_WS_Zm",
    vendor: "AwoX",
    description: "Connect-Z magnetic wall mountable light RCU",
    white_label: [
        #{ vendor: "EGLO", model: "900116" },
    ],
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["3", 3]] }),
        commands_on_off(),
        commands_level_ctrl(),
        commands_color_ctrl(),
    ],
});
