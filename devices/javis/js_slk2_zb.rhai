// JAVIS JS-SLK2-ZB — Intelligent biometric digital lock
// Port of the zigbee-herdsman-converters definition (src/devices/javis.ts, "JS-SLK2-ZB").

device(#{
    zigbee_model: ["JAVISLOCK"],
    fingerprint: [
        #{ model_id: "doorlock_5001", manufacturer_name: "Lmiot" },
        #{ model_id: "E321V000A03", manufacturer_name: "Vensi" },
    ],
    model: "JS-SLK2-ZB",
    vendor: "JAVIS",
    description: "Intelligent biometric digital lock",

    exposes: [
        e::battery(),
        e::action(["unlock"]),
    ],

    from_zigbee: [extend(#{ from_zigbee: [#{ cluster: "genBasic", types: ["attributeReport"], convert: |msg, meta| { let data = js_string(msg.data["16896"]).to_blob(); let at = |i| if i < data.len() { data[i] } else { () }; let result = #{ action: "unlock" }; let user = at.call(3); let source = at.call(5); let name = switch source { 0 => "pairing", 1 => "keypad", 2 => "rfid_card_unlock", 3 => "touch_unlock" }; if user != () { result.action_user = user; } if source != () { result.action_source = source; } if name != () { result.action_source_name = name; } result } }], responders: [#{ cluster: "genBasic", types: ["attributeReport"], respond: |msg, meta| [zcl::cancel_timers("lock"), zcl::timer("lock", 2000, zcl::publish_state(#{ action: "lock", state: "LOCK" }))] }] }), fz::battery()],
});
