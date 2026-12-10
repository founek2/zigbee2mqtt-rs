// EasyAccess EasyCode903G2.1 — EasyFinger V2
// Port of the zigbee-herdsman-converters definition (src/devices/easyaccess.ts, "EasyCode903G2.1").

device(#{
    zigbee_model: ["EasyCode903G2.1"],
    model: "EasyCode903G2.1",
    vendor: "EasyAccess",
    description: "EasyFinger V2",
    white_label: [
        #{ vendor: "Datek Wireless", model: "EasyCode903G2.1" },
    ],

    exposes: [
        e::lock(),
        e::battery(),
        e::sound_volume(),
        e::action(["zigbee_unlock", "lock", "rfid_unlock", "keypad_unlock"]),
        e::binary("auto_relock", access::STATE_SET, true, false).with_description("Auto relock after 7 seconds."),
    ],

    from_zigbee: [fz::lock(), #{ cluster: "closuresDoorLock", types: ["raw"], convert: |msg, meta| { let b = msg.data.raw; let names = #{ "13": "lock", "14": "zigbee_unlock", "3": "rfid_unlock", "0": "keypad_unlock" }; let at = |i| if i < b.len() { names.get(`${b[i]}`) } else { () }; let v = at.call(4); if v == "lock" || v == "zigbee_unlock" { return #{ action: v }; } let v = at.call(3); if v == () { #{} } else { #{ action: v } } } }, fz::battery()],
    to_zigbee: [tz::lock(), #{ key: ["auto_relock"], convert_set: |key, value, meta| #{ actions: [zcl::write("closuresDoorLock", "autoRelockTime", "uint32", if js_truthy(value) { 1 } else { 0 })], state: #{ auto_relock: value } } }, tz::lock_sound_volume()],

    configure: [
        zcl::bind("closuresDoorLock", #{ endpoint: 11 }),
        zcl::bind("genPowerCfg", #{ endpoint: 11 }),
        zcl::report("closuresDoorLock", "lockState", 0, 3600, 0, #{ endpoint: 11 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 11 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 11 }),
    ],
});
