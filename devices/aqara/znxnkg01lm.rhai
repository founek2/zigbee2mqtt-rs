// Aqara ZNXNKG01LM — Smart rotary knob H1 (with neutral)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.rkna01").

device(#{
    zigbee_model: ["lumi.switch.rkna01"],
    model: "ZNXNKG01LM",
    vendor: "Aqara",
    description: "Smart rotary knob H1 (with neutral)",
    ota: true,

    extend: [
        lumi::prevent_reset(),
        device_endpoints(#{ endpoints: [["left", 1], ["center", 2], ["right", 3]] }),
        lumi::on_off(#{ power_outage_memory: "binary", endpoint_names: ["left", "center", "right"] }),
        lumi::command_mode(),
        lumi::action(#{ action_lookup: [["hold", 0], ["single", 1], ["double", 2], ["release", 255]] }),
        lumi::knob_rotation(),
        lumi::electricity_meter(),
        lumi::power(),
        lumi::zigbee_ota(),
    ],
});
