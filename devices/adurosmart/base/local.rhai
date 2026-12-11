// AduroSmart extends of lib/adurosmart.ts written in Rhai. Scripts use them with
// `import "local";`.

// The remoteKey cluster of remote(actionLookup): its reportKey command
fn remote_key_cluster() {
    custom_cluster("remoteKey", 0xfccc, #{}, #{
        commands: #{
            reportKey: #{ id: 0x00, parameters: [
                #{ name: "key1Value", type: "uint8", max: 0xff },
                #{ name: "key2Value", type: "uint8", max: 0xff },
                #{ name: "keyMode", type: "uint8", max: 0xff },
            ] },
        },
    })
}

// remote(actionLookup) without its cluster: the action of key2Value (`actions[i]` for key i),
// remoteKey bound on endpoint 1
fn remote(actions) {
    extend(#{
        exposes: [e::action(actions)],
        from_zigbee: [#{ cluster: "remoteKey", types: ["commandReportKey"],
            convert: |msg, meta| {
                let key = msg.data.key2Value;
                if type_of(key) == "i64" && key >= 0 && key < actions.len() {
                    #{ action: actions[key] }
                } else {
                    ()
                }
            } }],
        configure: [zcl::bind("remoteKey", #{ endpoint: 1 })],
    })
}

// dimmerRemote()
fn dimmer_remote() { remote(["on", "up", "down", "off"]) }

// sceneRemote()
fn scene_remote() { remote(["toggle", "button_1", "button_2", "button_3"]) }
