// herdsman's src/lib/nodon.ts `nodonPilotWire(configureReporting)`: the pilot wire mode on the
// custom cluster customClusterNodOnPilotWire (0xfc00, manufacturer NodOn), which the definition
// adds with `custom_cluster(..)` before it. Scripts use it with `import "local";` as
// `local::pilot_wire(true)` in `extend`.

fn pilot_wire(configure_reporting) {
    let modes = [["off", 0], ["comfort", 1], ["eco", 2], ["frost_protection", 3], ["comfort_-1", 4], ["comfort_-2", 5]];
    let configure = [zcl::bind("customClusterNodOnPilotWire", #{ endpoint: 1 })];
    configure.push(if configure_reporting {
        zcl::report("customClusterNodOnPilotWire", "mode", 1, 3600, 0, #{ endpoint: 1 })
    } else {
        zcl::read("customClusterNodOnPilotWire", ["mode"], #{ endpoint: 1 })
    });
    extend(#{
        exposes: [e::enum_("pilot_wire_mode", access::ALL, ["comfort", "eco", "frost_protection", "off", "comfort_-1", "comfort_-2"])
            .with_description("Controls the target temperature of the heater, with respect to the temperature set on that heater. Possible values: comfort (target temperature = heater set temperature) eco (target temperature = heater set temperature - 3.5°C), frost_protection (target temperature = 7 to 8°C), off (heater stops heating), and the less commonly used comfort_-1 (target temperature = heater set temperature - 1°C), comfort_-2 (target temperature = heater set temperature - 2°C),.")],
        from_zigbee: [#{ cluster: "customClusterNodOnPilotWire", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let mode = msg.data.mode;
                let name = "unknown";
                for m in modes { if m[1] == mode { name = m[0]; } }
                #{ pilot_wire_mode: name }
            } }],
        to_zigbee: [#{ key: ["pilot_wire_mode"],
            convert_set: |key, value, meta| #{
                actions: [zcl::command("customClusterNodOnPilotWire", 0, [get_from_lookup(value, modes)])],
                state: #{ pilot_wire_mode: value } },
            convert_get: |key, meta| [zcl::read("customClusterNodOnPilotWire", [0], #{ manufacturer_code: 4747 })] }],
        configure: configure,
    })
}
