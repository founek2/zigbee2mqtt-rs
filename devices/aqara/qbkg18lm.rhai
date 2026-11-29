// Aqara QBKG18LM — Smart wall switch T1 (no neutral, double rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.b2lacn01").

device(#{
    zigbee_model: ["lumi.switch.b2lacn01"],
    model: "QBKG18LM",
    vendor: "Aqara",
    description: "Smart wall switch T1 (no neutral, double rocker)",
    ota: true,

    extend: [
        lumi::zigbee_ota(),
        device_endpoints(#{ endpoints: [["left", 1], ["right", 2]] }),
        lumi::on_off(#{ power_outage_memory: "binary", operation_mode: true, endpoint_names: ["left", "right"] }),
        lumi::led_disabled_night(),
        lumi::flip_indicator_light(),
        lumi::action(#{ action_lookup: [["single", 1], ["double", 2]], button_lookup: [["left", 41], ["right", 42], ["both", 51]] }),
        lumi::prevent_reset(),
    ],
});
