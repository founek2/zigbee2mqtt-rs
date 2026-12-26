// Sprut.device Drivent — Drivent window drive
// Port of the zigbee-herdsman-converters definition (src/devices/sprut.ts, "Drivent").

// `sprut.sendCommand({name, cluster, command, description})`: SEND sends the cluster's command
// (`entity.command(cluster, id, ..)`; these have no parameters), with Sprut's manufacturer code
fn send_command(name, command, description) {
    extend(#{
        exposes: [e::enum_(name, access::SET, ["SEND"]).with_description(description)],
        to_zigbee: [#{ key: [name],
            convert_set: |key, value, meta| #{ actions: [zcl::command("closuresWindowCovering", command, #{}, #{ manufacturer_code: 26214 })] } }],
    })
}

device(#{
    zigbee_model: ["Drivent"],
    model: "Drivent",
    vendor: "Sprut.device",
    description: "Drivent window drive",
    ota: true,

    extend: [
        custom_cluster("closuresWindowCovering", 258, #{  }, #{ commands: #{ "resetLimit": #{ id: 0, parameters: [] }, "openLimit": #{ id: 1, parameters: [] }, "closeLimit": #{ id: 2, parameters: [] }, "resetBlock": #{ id: 3, parameters: [] } } }),
        window_covering(#{ controls: ["lift"] }),
        enum_lookup(#{ name: "drive_state", cluster: "closuresWindowCovering", attribute: #{ id: 26121, type: 32 }, lookup: [["closing", 0], ["opening", 1], ["stopped", 2]], description: "Drive state", manufacturer_code: 26214, access: "STATE_GET" }),
        binary(#{ name: "blocked_jam", value_on: ["ON", true], value_off: ["OFF", false], cluster: "closuresWindowCovering", attribute: #{ id: 26122, type: 16 }, description: "Blocked after 5 jam", manufacturer_code: 26214, access: "STATE_GET" }),
        binary(#{ name: "blocked_many", value_on: ["ON", true], value_off: ["OFF", false], cluster: "closuresWindowCovering", attribute: #{ id: 26123, type: 16 }, description: "Blocked after 45 attempts", manufacturer_code: 26214, access: "STATE_GET" }),
        send_command("reset_block", "resetBlock", "Reset block"),
        numeric(#{ name: "speed", cluster: "closuresWindowCovering", attribute: #{ id: 26118, type: 32 }, value_min: 0, value_max: 100, value_step: 25, unit: "%", description: "Speed", manufacturer_code: 26214, access: "ALL" }),
        send_command("open_limit", "openLimit", "Set open limit"),
        send_command("close_limit", "closeLimit", "Set close limit"),
        send_command("reset_limit", "resetLimit", "Reset limits"),
        binary(#{ name: "calibrate", value_on: ["ON", true], value_off: ["OFF", false], cluster: "closuresWindowCovering", attribute: #{ id: 26117, type: 16 }, description: "Calibration", manufacturer_code: 26214, access: "ALL" }),
        binary(#{ name: "wifi", value_on: ["ON", true], value_off: ["OFF", false], cluster: 26112, attribute: #{ id: 26112, type: 16 }, description: "Enable Wifi AP", manufacturer_code: 26214, access: "ALL" }),
    ],
});
