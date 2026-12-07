// J.XUAN WSZ01 — Wireless switch
// Port of the zigbee-herdsman-converters definition (src/devices/jxuan.ts, "WSZ01").

device(#{
    zigbee_model: ["JD-SWITCH\u000002"],
    model: "WSZ01",
    vendor: "J.XUAN",
    description: "Wireless switch",

    exposes: [
        e::action(["release", "single", "double", "hold"]),
        e::battery(),
    ],

    from_zigbee: [#{ cluster: "65029", types: ["attributeReport"],
           convert: |msg, meta| #{ action: switch msg.data["1"] { 0 => "release", 1 => "single", 2 => "double", 3 => "hold", _ => "undefined" } } }, fz::battery()],
});
