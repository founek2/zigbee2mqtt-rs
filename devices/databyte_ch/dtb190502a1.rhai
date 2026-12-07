// databyte.ch DTB190502A1 — CC2530 based IO Board
// Port of the zigbee-herdsman-converters definition (src/devices/databyte.ts, "DTB190502A1").

device(#{
    zigbee_model: ["DTB190502A1"],
    model: "DTB190502A1",
    vendor: "databyte.ch",
    description: "CC2530 based IO Board",

    exposes: [
        e::binary("led_state", access::STATE, "ON", "OFF"),
        e::enum_("key_state", access::STATE, ["KEY_SYS", "KEY_UP", "KEY_DOWN", "KEY_NONE"]),
    ],

    from_zigbee: [#{ cluster: "genOnOff", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let d = msg.data;
               let result = #{};
               if d["41361"] != () { result.cpu_temperature = precision_round(d["41361"].to_float(), 2); }
               let key_state = switch d["41362"] { 0 => "KEY_SYS", 1 => "KEY_UP", 2 => "KEY_DOWN", 3 => "KEY_NONE" };
               if key_state != () { result.key_state = key_state; }
               let led_state = switch d["41363"] { 0 => "OFF", 1 => "ON" };
               if led_state != () { result.led_state = led_state; }
               result
           } }],
    to_zigbee: [#{ key: ["LED"],
           convert_set: |key, value, meta| {
               let v = if value == "default" { 1 } else { value };
               let v = get_from_lookup(v, [["OFF", 0], ["ON", 1]]);
               assert_number(v, key);
               [zcl::write("genBasic", 16400, "uint16", v)]
           } }],
});
