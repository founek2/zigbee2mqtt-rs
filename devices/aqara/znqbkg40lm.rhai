// Aqara ZNQBKG40LM — Smart wall switch Z1 (triple rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.acn054").

device(#{
    zigbee_model: ["lumi.switch.acn054"],
    model: "ZNQBKG40LM",
    vendor: "Aqara",
    description: "Smart wall switch Z1 (triple rocker)",
    ota: true,

    extend: [
        lumi::zigbee_ota(),
        lumi::prevent_reset(),
        device_endpoints(#{ endpoints: [["top", 1], ["center", 2], ["bottom", 3]] }),
        lumi::on_off(#{ operation_mode: true, power_outage_memory: "enum", lock_relay: true, endpoint_names: ["top", "center", "bottom"] }),
        lumi::action(#{ action_lookup: [["hold", 0], ["single", 1], ["double", 2], ["release", 255]], endpoint_names: ["top", "center", "bottom"] }),
        lumi::electricity_meter(),
        lumi::power(),
        lumi::led_disabled_night(),
        lumi::click_mode(#{ attribute: #{ id: 0x0286, type: 0x20 } }),
        lumi::set_event_mode(),
    ],
});
