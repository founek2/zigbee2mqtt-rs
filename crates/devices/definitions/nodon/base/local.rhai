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
