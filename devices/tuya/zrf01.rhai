// Tuya ZRF01 — Zigbee RF cloner with 8 slots
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZRF01").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_tdg4ckyh" },
    ],
    model: "ZRF01",
    vendor: "Tuya",
    description: "Zigbee RF cloner with 8 slots",

    exposes: [
        e::illuminance(),
        e::binary("state", access::STATE_SET, true, false).with_description("Enable RF learning mode. Must be enabled before 'Learn' can be pressed for any button."),
        e::binary("pack", access::STATE_SET, true, false).with_label("Packet Mode").with_description("Enable for 'Long Packet' mode, Disable for 'Short Packet' mode."),
        e::enum_("button_1", access::STATE_SET, ["Learn", "Delete", "Saved"]).with_label("Button 1 Code Learning").with_description("Press 'Learn' to clone RF code. Press 'Delete' to clear RF code. 'Saved' gets enabled automatically after successful RF cloning."),
        e::enum_("button_2", access::STATE_SET, ["Learn", "Delete", "Saved"]).with_label("Button 2 Code Learning").with_description("Press 'Learn' to clone RF code. Press 'Delete' to clear RF code. 'Saved' gets enabled automatically after successful RF cloning."),
        e::enum_("button_3", access::STATE_SET, ["Learn", "Delete", "Saved"]).with_label("Button 3 Code Learning").with_description("Press 'Learn' to clone RF code. Press 'Delete' to clear RF code. 'Saved' gets enabled automatically after successful RF cloning."),
        e::enum_("button_4", access::STATE_SET, ["Learn", "Delete", "Saved"]).with_label("Button 4 Code Learning").with_description("Press 'Learn' to clone RF code. Press 'Delete' to clear RF code. 'Saved' gets enabled automatically after successful RF cloning."),
        e::enum_("button_5", access::STATE_SET, ["Learn", "Delete", "Saved"]).with_label("Button 5 Code Learning").with_description("Press 'Learn' to clone RF code. Press 'Delete' to clear RF code. 'Saved' gets enabled automatically after successful RF cloning."),
        e::enum_("button_6", access::STATE_SET, ["Learn", "Delete", "Saved"]).with_label("Button 6 Code Learning").with_description("Press 'Learn' to clone RF code. Press 'Delete' to clear RF code. 'Saved' gets enabled automatically after successful RF cloning."),
        e::enum_("button_7", access::STATE_SET, ["Learn", "Delete", "Saved"]).with_label("Button 7 Code Learning").with_description("Press 'Learn' to clone RF code. Press 'Delete' to clear RF code. 'Saved' gets enabled automatically after successful RF cloning."),
        e::enum_("button_8", access::STATE_SET, ["Learn", "Delete", "Saved"]).with_label("Button 8 Code Learning").with_description("Press 'Learn' to clone RF code. Press 'Delete' to clear RF code. 'Saved' gets enabled automatically after successful RF cloning."),
        e::enum_("start_1", access::SET, ["Transmit"]).with_label("Button 1 Code Transmit").with_description("Press 'Transmit' to send saved code."),
        e::enum_("start_2", access::SET, ["Transmit"]).with_label("Button 2 Code Transmit").with_description("Press 'Transmit' to send saved code."),
        e::enum_("start_3", access::SET, ["Transmit"]).with_label("Button 3 Code Transmit").with_description("Press 'Transmit' to send saved code."),
        e::enum_("start_4", access::SET, ["Transmit"]).with_label("Button 4 Code Transmit").with_description("Press 'Transmit' to send saved code."),
        e::enum_("start_5", access::SET, ["Transmit"]).with_label("Button 5 Code Transmit").with_description("Press 'Transmit' to send saved code."),
        e::enum_("start_6", access::SET, ["Transmit"]).with_label("Button 6 Code Transmit").with_description("Press 'Transmit' to send saved code."),
        e::enum_("start_7", access::SET, ["Transmit"]).with_label("Button 7 Code Transmit").with_description("Press 'Transmit' to send saved code."),
        e::enum_("start_8", access::SET, ["Transmit"]).with_label("Button 8 Code Transmit").with_description("Press 'Transmit' to send saved code."),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [117, "state", "raw"],
            [118, "pack", "raw"],
            [119, "illuminance", "raw"],
            [101, "button_1", #{ lookup: #{ "Learn": tuya::enum_(0), "Delete": tuya::enum_(2), "Saved": tuya::enum_(1) } }],
            [102, "button_2", #{ lookup: #{ "Learn": tuya::enum_(0), "Delete": tuya::enum_(2), "Saved": tuya::enum_(1) } }],
            [103, "button_3", #{ lookup: #{ "Learn": tuya::enum_(0), "Delete": tuya::enum_(2), "Saved": tuya::enum_(1) } }],
            [104, "button_4", #{ lookup: #{ "Learn": tuya::enum_(0), "Delete": tuya::enum_(2), "Saved": tuya::enum_(1) } }],
            [105, "button_5", #{ lookup: #{ "Learn": tuya::enum_(0), "Delete": tuya::enum_(2), "Saved": tuya::enum_(1) } }],
            [106, "button_6", #{ lookup: #{ "Learn": tuya::enum_(0), "Delete": tuya::enum_(2), "Saved": tuya::enum_(1) } }],
            [107, "button_7", #{ lookup: #{ "Learn": tuya::enum_(0), "Delete": tuya::enum_(2), "Saved": tuya::enum_(1) } }],
            [108, "button_8", #{ lookup: #{ "Learn": tuya::enum_(0), "Delete": tuya::enum_(2), "Saved": tuya::enum_(1) } }],
            [109, "start_1", #{ lookup: #{ "Transmit": tuya::enum_(0) } }],
            [110, "start_2", #{ lookup: #{ "Transmit": tuya::enum_(0) } }],
            [111, "start_3", #{ lookup: #{ "Transmit": tuya::enum_(0) } }],
            [112, "start_4", #{ lookup: #{ "Transmit": tuya::enum_(0) } }],
            [113, "start_5", #{ lookup: #{ "Transmit": tuya::enum_(0) } }],
            [114, "start_6", #{ lookup: #{ "Transmit": tuya::enum_(0) } }],
            [115, "start_7", #{ lookup: #{ "Transmit": tuya::enum_(0) } }],
            [116, "start_8", #{ lookup: #{ "Transmit": tuya::enum_(0) } }],
        ]),
    ],
});
