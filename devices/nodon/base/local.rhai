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

// lib/nodon.ts switchTypeOnOff / switchTypeWindowCovering: the wired switch type (manufacturer
// specific attribute 0x1001 of genOnOff / closuresWindowCovering), exposed only on firmware
// newer than 3.4.0 (strict semver) and not on the dummy device
fn switch_type(name, cluster, endpoint_name) {
    let args = #{ name: name, lookup: [["bistable", 0], ["monostable", 1], ["auto_detect", 2]], cluster: cluster,
        attribute: #{ id: 0x1001, type: 48 }, description: "Select the switch type wire to the device.", manufacturer_code: 4747 };
    if endpoint_name != () { args.endpoint_name = endpoint_name; }
    when_sw_build(enum_lookup(args), "gt", "3.4.0", #{})
}
fn switch_type_on_off() { switch_type("switch_type_on_off", "genOnOff", ()) }
fn switch_type_on_off(endpoint_name) { switch_type("switch_type_on_off", "genOnOff", endpoint_name) }
fn switch_type_window_covering() { switch_type("switch_type_window_covering", "closuresWindowCovering", ()) }

// lib/nodon.ts impulseMode: the impulse duration (genOnOff attribute 0x0001, manufacturer NodOn),
// exposed like switch_type only on firmware newer than 3.4.0
fn impulse_mode() {
    let args = #{ name: "impulse_mode_configuration", unit: "ms", cluster: "genOnOff",
        attribute: #{ id: 0x0001, type: 0x21 }, value_min: 0, value_max: 10000, scale: 1,
        description: "Set the impulse duration in milliseconds (set value to 0 to deactivate the impulse mode).",
        manufacturer_code: 4747 };
    when_sw_build(numeric(args), "gt", "3.4.0", #{})
}
