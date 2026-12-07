// databyte.ch Touch4 — Wall touchsensor with 4 keys
// Port of the zigbee-herdsman-converters definition (src/devices/databyte.ts, "Touch4").

device(#{
    zigbee_model: ["DTB-ED2011-014"],
    model: "Touch4",
    vendor: "databyte.ch",
    description: "Wall touchsensor with 4 keys",

    exposes: [
        e::battery(),
        e::binary("key_1", access::STATE, "ON", "OFF"),
        e::binary("key_2", access::STATE, "ON", "OFF"),
        e::binary("key_3", access::STATE, "ON", "OFF"),
        e::binary("key_4", access::STATE, "ON", "OFF"),
    ],

    from_zigbee: [#{ cluster: "genOnOff", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let d = msg.data;
               #{ key_1: if d["41361"] == 1 { "ON" } else { "OFF" }, key_2: if d["41362"] == 1 { "ON" } else { "OFF" },
                  key_3: if d["41363"] == 1 { "ON" } else { "OFF" }, key_4: if d["41364"] == 1 { "ON" } else { "OFF" } }
           } }, fz::battery()],
});
