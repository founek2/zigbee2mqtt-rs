// Aqara QBKG17LM — Smart wall switch T1 (no neutral, single rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.b1lacn01").

device(#{
    zigbee_model: ["lumi.switch.b1lacn01"],
    model: "QBKG17LM",
    vendor: "Aqara",
    description: "Smart wall switch T1 (no neutral, single rocker)",
    ota: true,

    extend: [
        lumi::zigbee_ota(),
        lumi::on_off(#{ power_outage_memory: "binary", operation_mode: true }),
        lumi::led_disabled_night(),
        lumi::flip_indicator_light(),
        lumi::action(#{ action_lookup: [["single", 1], ["double", 2]] }),
        lumi::prevent_reset(),
    ],
});
