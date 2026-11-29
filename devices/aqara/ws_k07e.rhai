// Aqara WS-K07E — Light switch H2 EU (single rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.agl009").

device(#{
    zigbee_model: ["lumi.switch.agl009"],
    model: "WS-K07E",
    vendor: "Aqara",
    description: "Light switch H2 EU (single rocker)",
    ota: true,

    extend: [
        lumi::zigbee_ota(),
        lumi::prevent_leave(),
        device_endpoints(#{ endpoints: [["up", 1], ["down", 4]] }),
        bind_cluster(#{ endpoint_names: ["up", "down"], cluster: "manuSpecificLumi", cluster_type: "input" }),
        bind_cluster(#{ endpoint_names: ["up"], cluster: "genOnOff", cluster_type: "input" }),
        // configuring reporting for current fails (zigbee2mqtt#27525)
        electricity_meter(#{ voltage: false, current: #{ divisor: 1, multiplier: 1 }, configure_reporting: false }),
        lumi::led_indicator(),
        lumi::flip_indicator_light(),
        lumi::action(#{ endpoint_names: ["up", "down"], action_lookup: [["hold", 0], ["single", 1], ["double", 2], ["release", 255]] }),
        lumi::on_off(#{ power_outage_memory: "enum", endpoint_names: ["up"] }),
        lumi::operation_mode(#{ description: "Decoupled mode for switch", endpoint_name: "up" }),
        lumi::lock_relay(#{ description: "Lock switch", endpoint_name: "up" }),
        lumi::multi_click(#{ description: "Multi-click mode for down button", endpoint_name: "down" }),
    ],
});
