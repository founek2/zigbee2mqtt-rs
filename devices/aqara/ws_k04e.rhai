// Aqara WS-K04E — Light Switch H2 US (quadruple rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.agl006").

device(#{
    zigbee_model: ["lumi.switch.agl006"],
    model: "WS-K04E",
    vendor: "Aqara",
    description: "Light Switch H2 US (quadruple rocker)",
    ota: true,

    from_zigbee: [fz::on_off(), lumi::action_multistate(), lumi::fz_specific()],

    extend: [
        lumi::zigbee_ota(),
        lumi::prevent_reset(),
        device_endpoints(#{ endpoints: [["top", 1], ["center", 2], ["bottom", 3], ["wireless", 4]] }),
        bind_cluster(#{ endpoint_names: ["top", "center", "bottom", "wireless"], cluster: "manuSpecificLumi", cluster_type: "input" }),
        bind_cluster(#{ endpoint_names: ["top", "center", "bottom"], cluster: "genOnOff", cluster_type: "input" }),
        lumi::power(),
        lumi::on_off(#{ operation_mode: true, power_outage_memory: "enum", lock_relay: true, endpoint_names: ["top", "center", "bottom"] }),
        lumi::action(#{ action_lookup: [["hold", 0], ["single", 1], ["double", 2], ["release", 255]], endpoint_names: ["top", "center", "bottom", "wireless"] }),
        lumi::multi_click(#{ description: "Multi-click mode for wireless button", endpoint_name: "wireless" }),
        lumi::led_disabled_night(),
        lumi::flip_indicator_light(),
        lumi::switch_mode(),
    ],
});
