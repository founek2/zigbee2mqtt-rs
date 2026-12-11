// Perenio PEHWE20 — Two channel single wire mini-relay
// Port of the zigbee-herdsman-converters definition (src/devices/perenio.ts, "PEHWE20").

device(#{
    zigbee_model: ["PEHWE20", "PEHWE2X"],
    model: "PEHWE20",
    vendor: "Perenio",
    description: "Two channel single wire mini-relay",
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config").with_endpoint("l1"),
        e::enum_("switch_type", access::ALL, ["maintained_state", "maintained_toggle", "momentary_state", "momentary_press", "momentary_release"]).with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config").with_endpoint("l2"),
        e::enum_("switch_type", access::ALL, ["maintained_state", "maintained_toggle", "momentary_state", "momentary_press", "momentary_release"]).with_endpoint("l2"),
        e::numeric("last_message_lqi", access::STATE).with_unit("lqi").with_description("LQI seen by the device").with_value_min(0).with_value_max(255),
        e::numeric("last_message_rssi", access::STATE).with_unit("dB").with_description("RSSI seen by the device").with_value_min(-128).with_value_max(127),
    ],

    from_zigbee: [fz::on_off(), fz::power_on_behavior(), #{ cluster: "haDiagnostic", types: ["attributeReport", "readResponse"], convert: |msg, meta| { let r = #{}; if msg.data.lastMessageLqi != () { r.last_message_lqi = msg.data.lastMessageLqi; } if msg.data.lastMessageRssi != () { r.last_message_rssi = msg.data.lastMessageRssi; } r } }, #{ cluster: "genMultistateValue", types: ["attributeReport", "readResponse"], convert: |msg, meta| { let r = #{}; if msg.data.presentValue != () { let t = switch msg.data.presentValue { 1 => "momentary_state", 16 => "maintained_state", 204 => "maintained_toggle", 205 => "momentary_release", 220 => "momentary_press" }; if t != () { r[postfix_with_endpoint_name("switch_type", msg, meta)] = t; } } r } }],
    to_zigbee: [tz::on_off(), tz::power_on_behavior(), #{ key: ["switch_type"], convert_set: |key, value, meta| { assert_string(value, key); #{ actions: [zcl::write("genMultistateValue", "presentValue", "uint16", get_from_lookup(value, [["momentary_state", 1], ["maintained_state", 16], ["maintained_toggle", 204], ["momentary_release", 205], ["momentary_press", 220]]))], state: #{ switch_type: value } } }, convert_get: |key, meta| [zcl::read("genMultistateValue", ["presentValue"])] }],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("haDiagnostic", #{ endpoint: 10 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 2 }),
        zcl::report("haDiagnostic", "lastMessageLqi", 5, 60, 0, #{ endpoint: 10 }),
        zcl::report("haDiagnostic", "lastMessageRssi", 5, 60, 0, #{ endpoint: 10 }),
        zcl::read("genOnOff", ["onOff", "startUpOnOff"], #{ endpoint: 1 }),
        zcl::read("genOnOff", ["onOff", "startUpOnOff"], #{ endpoint: 2 }),
        zcl::read("genMultistateValue", ["presentValue"], #{ endpoint: 1 }),
        zcl::read("genMultistateValue", ["presentValue"], #{ endpoint: 2 }),
        zcl::read("haDiagnostic", ["lastMessageLqi", "lastMessageRssi"], #{ endpoint: 10 }),
    ],
});
