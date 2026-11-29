// Aqara WS-K03E — Light Switch H2 US (2 Buttons, 2 Channels)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.agl005").

device(#{
    zigbee_model: ["lumi.switch.agl005"],
    model: "WS-K03E",
    vendor: "Aqara",
    description: "Light Switch H2 US (2 Buttons, 2 Channels)",
    ota: true,

    from_zigbee: [fz::on_off(), lumi::action_multistate(), lumi::fz_specific()],

    extend: [
        lumi::zigbee_ota(),
        lumi::prevent_reset(),
        device_endpoints(#{ endpoints: [["up", 1], ["down", 2]] }),
        bind_cluster(#{ endpoint_names: ["up", "down"], cluster: "manuSpecificLumi", cluster_type: "input" }),
        bind_cluster(#{ endpoint_names: ["up", "down"], cluster: "genOnOff", cluster_type: "input" }),
        lumi::power(),
        lumi::on_off(#{ operation_mode: true, power_outage_memory: "enum", lock_relay: true, endpoint_names: ["up", "down"] }),
        lumi::action(#{ action_lookup: [["hold", 0], ["single", 1], ["double", 2], ["release", 255]], endpoint_names: ["up", "down"] }),
        lumi::led_disabled_night(),
        lumi::flip_indicator_light(),
        lumi::switch_mode(),
    ],
});
