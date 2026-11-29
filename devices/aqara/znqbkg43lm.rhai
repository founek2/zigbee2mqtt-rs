// Aqara ZNQBKG43LM — Smart wall switch Z1 Pro (double rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.acn057").

device(#{
    zigbee_model: ["lumi.switch.acn057"],
    model: "ZNQBKG43LM",
    vendor: "Aqara",
    description: "Smart wall switch Z1 Pro (double rocker)",
    ota: true,

    extend: [
        lumi::zigbee_ota(),
        lumi::prevent_reset(),
        device_endpoints(#{ endpoints: [["top", 1], ["bottom", 2]] }),
        lumi::on_off(#{ operation_mode: true, power_outage_memory: "enum", lock_relay: true, endpoint_names: ["top", "bottom"] }),
        lumi::action(#{ action_lookup: [["hold", 0], ["single", 1], ["double", 2], ["release", 255]], endpoint_names: ["top", "bottom"], extra_actions: ["slider_single", "slider_double", "slider_hold", "slider_up", "slider_down"] }),
        lumi::electricity_meter(),
        lumi::power(),
        lumi::led_disabled_night(),
        lumi::click_mode(#{ attribute: #{ id: 0x0286, type: 0x20 } }),
        lumi::slider(),
        lumi::switch_mode(),
    ],
});
