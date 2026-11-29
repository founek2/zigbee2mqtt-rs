// Aqara WS-K02E — Light Switch H2 US (double rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.agl004").

device(#{
    zigbee_model: ["lumi.switch.agl004"],
    model: "WS-K02E",
    vendor: "Aqara",
    description: "Light Switch H2 US (double rocker)",
    ota: true,

    from_zigbee: [fz::on_off(), lumi::action_multistate(), lumi::fz_specific()],

    extend: [
        lumi::zigbee_ota(),
        lumi::prevent_reset(),
        device_endpoints(#{ endpoints: [["top", 1], ["wireless", 4]] }),
        bind_cluster(#{ endpoint_names: ["top", "wireless"], cluster: "manuSpecificLumi", cluster_type: "input" }),
        bind_cluster(#{ endpoint_names: ["top"], cluster: "genOnOff", cluster_type: "input" }),
        lumi::power(),
        lumi::on_off(#{ operation_mode: true, power_outage_memory: "enum", lock_relay: true, endpoint_names: ["top"] }),
        lumi::action(#{ action_lookup: [["hold", 0], ["single", 1], ["double", 2], ["release", 255]], endpoint_names: ["top", "wireless"] }),
        lumi::multi_click(#{ description: "Multi-click mode for wireless button", endpoint_name: "wireless" }),
        lumi::led_disabled_night(),
        lumi::flip_indicator_light(),
        lumi::switch_mode(),
    ],
});
