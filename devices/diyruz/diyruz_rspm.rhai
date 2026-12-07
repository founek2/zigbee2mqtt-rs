// DIYRuZ DIYRuZ_rspm — DIYRuZ relay switch power meter
// Port of the zigbee-herdsman-converters definition (src/devices/diyruz.ts, "DIYRuZ_rspm").

device(#{
    zigbee_model: ["DIYRuZ_rspm"],
    model: "DIYRuZ_rspm",
    vendor: "DIYRuZ",
    description: "DIYRuZ relay switch power meter",
    endpoints: #{ "default": 8 },

    exposes: [
        e::switch_(),
        e::power(),
        e::current(),
        e::numeric("cpu_temperature", access::STATE).with_label("CPU temperature").with_unit("°C").with_description("Temperature of the CPU"),
        e::action(["hold", "release"]),
    ],

    from_zigbee: [#{ cluster: "genOnOff", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let d = msg.data;
               let round = |v| if v == () { () } else { precision_round(v.to_float(), 2) };
               let power = round.call(d["41364"]);
               #{
                   state: if d.onOff == 1 { "ON" } else { "OFF" },
                   cpu_temperature: round.call(d["41361"]),
                   power: power,
                   current: if power == () { () } else { precision_round(power / 230.0, 2) },
                   action: if d["41367"] == 1 { "hold" } else { "release" },
               }
           } }],
    to_zigbee: [tz::on_off()],
});
