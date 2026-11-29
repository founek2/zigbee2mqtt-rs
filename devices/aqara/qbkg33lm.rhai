// Aqara QBKG33LM — Smart wall switch T1 (no neutral, triple rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.b3l01").

device(#{
    zigbee_model: ["lumi.switch.b3l01"],
    model: "QBKG33LM",
    vendor: "Aqara",
    description: "Smart wall switch T1 (no neutral, triple rocker)",
    ota: true,

    extend: [
        lumi::zigbee_ota(),
        device_endpoints(#{ endpoints: [["left", 1], ["center", 2], ["right", 3]] }),
        lumi::on_off(#{ power_outage_memory: "binary", operation_mode: true, endpoint_names: ["left", "center", "right"] }),
        lumi::led_disabled_night(),
        lumi::flip_indicator_light(),
        lumi::action(#{ action_lookup: [["single", 1], ["double", 2]], button_lookup: [["left", 41], ["center", 42], ["right", 43], ["left_center", 51], ["left_right", 52], ["center_right", 53], ["all", 61]] }),
        lumi::prevent_reset(),
    ],
});
