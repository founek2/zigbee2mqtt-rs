// SONOFF SNZB-01M — Four-way wireless button
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["SNZB-01M"],
    model: "SNZB-01M",
    vendor: "SONOFF",
    description: "Four-way wireless button",
    ota: true,
    // fzLocal.key_action_event: the button is the endpoint
    from_zigbee: [#{
        cluster: "customSonoffSnzb01m",
        types: ["attributeReport", "readResponse"],
        convert: |msg, meta| {
            if !("keyActionEvent" in msg.data) { return (); }
            let event = switch msg.data.keyActionEvent { 1 => "single", 2 => "double", 3 => "long", 4 => "triple" };
            if type_of(event) == "()" { return (); }
            #{ action: `${event}_button_${msg.endpoint}` }
        },
    }],
    exposes: [e::action([
        "single_button_1", "double_button_1", "long_button_1", "triple_button_1",
        "single_button_2", "double_button_2", "long_button_2", "triple_button_2",
        "single_button_3", "double_button_3", "long_button_3", "triple_button_3",
        "single_button_4", "double_button_4", "long_button_4", "triple_button_4",
    ])],
    extend: [
        battery(#{ percentage: true, percentage_reporting: true }),
        custom_cluster("customSonoffSnzb01m", 0xfc12, #{ keyActionEvent: #{ id: 0x0000, type: "uint8" } }),
    ],
});
