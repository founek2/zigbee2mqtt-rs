// Aqara ZNQBKG42LM — Smart wall switch Z1 Pro (single rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.acn056").

device(#{
    zigbee_model: ["lumi.switch.acn056"],
    model: "ZNQBKG42LM",
    vendor: "Aqara",
    description: "Smart wall switch Z1 Pro (single rocker)",
    ota: true,

    extend: [
        lumi::zigbee_ota(),
        lumi::prevent_reset(),
        lumi::on_off(#{ operation_mode: true, power_outage_memory: "enum", lock_relay: true }),
        lumi::action(#{ extra_actions: ["slider_single", "slider_double", "slider_hold", "slider_up", "slider_down"] }),
        lumi::electricity_meter(),
        lumi::power(),
        lumi::led_disabled_night(),
        lumi::click_mode(#{ attribute: #{ id: 0x0286, type: 0x20 } }),
        lumi::slider(),
        lumi::switch_mode(),
    ],
});
