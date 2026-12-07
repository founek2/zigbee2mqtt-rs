// DIYRuZ DIYRuZ_R8_8 — DiY 8 Relays + 8 switches
// Port of the zigbee-herdsman-converters definition (src/devices/diyruz.ts, "DIYRuZ_R8_8").

device(#{
    zigbee_model: ["DIYRuZ_R8_8"],
    model: "DIYRuZ_R8_8",
    vendor: "DIYRuZ",
    description: "DiY 8 Relays + 8 switches",

    from_zigbee: [#{ cluster: "genMultistateInput", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let action = switch msg.data.presentValue { 0 => "release", 1 => "single", 2 => "double", 3 => "tripple", 4 => "hold", _ => "undefined" };
               #{ action: postfix_with_endpoint_name(action, msg, meta) }
           } }],

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3], ["l4", 4], ["l5", 5], ["l6", 6], ["l7", 7], ["l8", 8]] }),
        on_off(#{ endpoint_names: ["l1", "l2", "l3", "l4", "l5", "l6", "l7", "l8"] }),
    ],
});
