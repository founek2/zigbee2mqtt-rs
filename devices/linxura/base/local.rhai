// Modern extend local to herdsman's src/devices/linxura.ts. Scripts use it with
// `import "local";` as `local::linxura_button(12)`.

// linxuraButton(buttonCount): the IAS zone status encodes button and action: 6 values per
// button from 1, offsets 0 / 2 / 4 are click / double_click / hold
fn linxura_button(button_count) {
    let types = ["click", "double_click", "hold"];
    let actions = [];
    for b in 1..=button_count { for t in types { actions.push(`button_${b}_${t}`); } }
    [extend(#{
        exposes: [e::action(actions)],
        from_zigbee: [#{ cluster: "ssIasZone", types: ["attributeReport", "readResponse", "commandStatusChangeNotification"],
            convert: |msg, meta| {
                let z = if msg.data.contains("zonestatus") { msg.data.zonestatus } else { msg.data.zoneStatus };
                if type_of(z) != "i64" || z < 1 || z > button_count * 6 - 1 { return (); }
                let offset = (z - 1) % 6;
                if offset != 0 && offset != 2 && offset != 4 { return (); }
                #{ action: `button_${(z - 1) / 6 + 1}_${types[offset / 2]}` }
            } }],
    }), bind_cluster("ssIasZone")]
}
