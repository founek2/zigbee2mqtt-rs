// IKEA extends of lib/ikea.ts that are plain data or self-contained converters. Scripts use
// them with `import "local";` as `local::gen_scenes_cluster()`.

// addIkeaGenScenesCluster(): the arrow commands IKEA remotes send on genScenes
fn gen_scenes_cluster() {
    custom_cluster("genScenes", 0x0005, #{}, #{
        commands: #{
            tradfriArrowSingle: #{ id: 0x07, parameters: [
                #{ name: "value", type: "uint16", max: 0xffff },
                #{ name: "value2", type: "uint16", max: 0xffff },
            ] },
            tradfriArrowHold: #{ id: 0x08, parameters: [#{ name: "value", type: "uint16", max: 0xffff }] },
            tradfriArrowRelease: #{ id: 0x09, parameters: [#{ name: "value", type: "uint16", max: 0xffff }] },
        },
    })
}

// ikeaBilresaDouble(): a double press of the BILRESA buttons arrives as an arrow command
fn bilresa_double() {
    extend(#{
        exposes: [e::action(["off_double", "on_double"])],
        from_zigbee: [#{ cluster: "genScenes", types: ["commandTradfriArrowSingle"],
            convert: |msg, meta| {
                if already_processed(msg, meta) { return (); }
                #{ action: `${if msg.data.value == 257 { "off" } else { "on" }}_double` }
            } }],
    })
}
