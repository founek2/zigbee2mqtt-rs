// Aqara ZNXNKG02LM — Smart rotary knob H1 (wireless)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.remote.rkba01").

device(#{
    zigbee_model: ["lumi.remote.rkba01"],
    model: "ZNXNKG02LM",
    vendor: "Aqara",
    description: "Smart rotary knob H1 (wireless)",
    version: "0.0.1",

    configure: [
        zcl::attach_input_cluster("manuSpecificLumi", #{ endpoint: 1 }),
    ],

    extend: [
        lumi::manu_specific_cluster(),
        quirk_checkin_interval("1_HOUR"),
        lumi::prevent_reset(),
        lumi::command_mode(),
        lumi::action(#{ action_lookup: [["hold", 0], ["single", 1], ["double", 2], ["release", 255]] }),
        lumi::battery(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
        lumi::knob_rotation(),
        enum_lookup(#{
            name: "sensitivity",
            lookup: [["low", 720], ["medium", 360], ["high", 180]],
            cluster: "manuSpecificLumi",
            attribute: #{ id: 0x0234, type: 0x21 },
            description: "Rotation sensitivity",
            manufacturer_code: lumi::MANUFACTURER_CODE,
        }),
    ],
});
