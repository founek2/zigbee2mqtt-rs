// Aqara ZNQBKG38LM — Smart wall switch Z1 (single rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.acn048").

device(#{
    zigbee_model: ["lumi.switch.acn048"],
    model: "ZNQBKG38LM",
    vendor: "Aqara",
    description: "Smart wall switch Z1 (single rocker)",
    ota: true,

    extend: [
        lumi::zigbee_ota(),
        lumi::prevent_reset(),
        lumi::on_off(#{ operation_mode: true, power_outage_memory: "enum", lock_relay: true }),
        lumi::action(),
        lumi::electricity_meter(),
        lumi::power(),
        lumi::led_disabled_night(),
        lumi::click_mode(#{ attribute: #{ id: 0x0286, type: 0x20 } }),
        lumi::set_event_mode(),
    ],
});
