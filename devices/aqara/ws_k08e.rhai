// Aqara WS-K08E — Light switch H2 EU (double rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.agl010").

device(#{
    zigbee_model: ["lumi.switch.agl010"],
    model: "WS-K08E",
    vendor: "Aqara",
    description: "Light switch H2 EU (double rocker)",
    ota: true,

    extend: [
        lumi::zigbee_ota(),
        lumi::prevent_leave(),
        device_endpoints(#{ endpoints: [["left", 1], ["right", 2], ["left_down", 4], ["right_down", 5]] }),
        bind_cluster(#{ endpoint_names: ["left", "left_down", "right", "right_down"], cluster: "manuSpecificLumi", cluster_type: "input" }),
        bind_cluster(#{ endpoint_names: ["left", "right"], cluster: "genOnOff", cluster_type: "input" }),
        // configuring reporting for current fails (zigbee2mqtt#27525)
        electricity_meter(#{ voltage: false, current: #{ divisor: 1, multiplier: 1 }, configure_reporting: false }),
        lumi::led_indicator(),
        lumi::flip_indicator_light(),
        lumi::action(#{ endpoint_names: ["left", "left_down", "right", "right_down"], action_lookup: [["hold", 0], ["single", 1], ["double", 2], ["release", 255]] }),
        lumi::on_off(#{ power_outage_memory: "enum", endpoint_names: ["left", "right"] }),
        lumi::operation_mode(#{ description: "Decoupled mode for left switch", endpoint_name: "left" }),
        lumi::operation_mode(#{ description: "Decoupled mode for right switch", endpoint_name: "right" }),
        lumi::lock_relay(#{ description: "Lock left switch", endpoint_name: "left" }),
        lumi::lock_relay(#{ description: "Lock right switch", endpoint_name: "right" }),
        lumi::multi_click(#{ description: "Multi-click mode for left down button", endpoint_name: "left_down" }),
        lumi::multi_click(#{ description: "Multi-click mode for right down button", endpoint_name: "right_down" }),
        identify(),
    ],
});
