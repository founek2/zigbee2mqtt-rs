// Aqara QBKG20LM — Smart wall switch T1 (with neutral, double rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.b2nacn01").

device(#{
    zigbee_model: ["lumi.switch.b2nacn01"],
    model: "QBKG20LM",
    vendor: "Aqara",
    description: "Smart wall switch T1 (with neutral, double rocker)",
    ota: true,
    device_type: "Router",

    extend: [
        force_power_source("Mains (single phase)"),
        lumi::zigbee_ota(),
        device_endpoints(#{ endpoints: [["left", 1], ["right", 2]] }),
        lumi::on_off(#{ power_outage_memory: "binary", operation_mode: true, endpoint_names: ["left", "right"] }),
        lumi::led_disabled_night(),
        lumi::flip_indicator_light(),
        lumi::action(#{ action_lookup: [["single", 1], ["double", 2]], button_lookup: [["left", 41], ["right", 42], ["both", 51]] }),
        lumi::electricity_meter(),
        lumi::power(),
        lumi::prevent_reset(),
    ],
});
