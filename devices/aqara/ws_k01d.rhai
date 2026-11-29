// Aqara WS-K01D — Smart wall switch H1 20A (with neutral, single rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.acn061").

device(#{
    zigbee_model: ["lumi.switch.acn061"],
    model: "WS-K01D",
    vendor: "Aqara",
    description: "Smart wall switch H1 20A (with neutral, single rocker)",
    ota: true,

    extend: [
        lumi::zigbee_ota(),
        lumi::prevent_reset(),
        lumi::on_off(#{ operation_mode: true, power_outage_memory: "binary" }),
        lumi::action(#{ action_lookup: [["single", 1], ["double", 2]] }),
        lumi::electricity_meter(),
        lumi::power(),
        lumi::led_disabled_night(),
        lumi::set_event_mode(),
        lumi::flip_indicator_light(),
    ],
});
