// MakeDIY MD-GATE-ZB1 — Gate controller with main and optional pedestrian pulse and one or two limit contacts
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "MD-GATE-ZB1").
// herdsman keeps the contacts last seen in a WeakMap per device: here the store, key "md_gate_contacts".

// mdGateModeOf
fn md_gate_mode(device) {
    let mode = if device.meta == () { () } else { device.meta.mdGateSensorMode };
    if mode == "two" || mode == "Kaks andurit" { "two" } else { "one" }
}

// mdGateContactValue: a ZCL boolean as true / false, `()` for anything else
fn md_gate_contact_value(value) {
    if value == true || value == 1 { return true; }
    if value == false || value == 0 { return false; }
    ()
}

// mdGateGateState
fn md_gate_gate_state(values, mode) {
    if type_of(values.closed) != "bool" { return "unknown"; }
    if mode == "one" { return if values.closed { "closed" } else { "open" }; }
    if type_of(values.open) != "bool" { return "unknown"; }
    if values.closed && values.open { return "sensor_error"; }
    if values.closed { return "closed"; }
    if values.open { return "open"; }
    "intermediate"
}

// mdGateStateFor
fn md_gate_state_for(meta) {
    let mode = md_gate_mode(meta.device);
    #{ sensor_mode: mode, gate_state: md_gate_gate_state(store_get(meta, "md_gate_contacts", #{}), mode) }
}

// mdGateDisableReporting: the SDK sends contact reports itself, so scheduled reports (old
// configurations included) end; the ESP answers FAILURE for one already absent
fn md_gate_disable_reporting(cluster, endpoint) {
    let attribute = if cluster == "genOnOff" { "onOff" } else { "presentValue" };
    let change = if cluster == "genAnalogOutput" { 100 } else { () };
    zcl::ignore_status([zcl::report(cluster, attribute, 0, 65535, change, #{ endpoint: endpoint })], ["FAILURE"])
}

// mdGateGatePulse: a pulse is the command `on`, not an attribute write
fn md_gate_gate_pulse(property, endpoint_id) {
    let pedestrian = property == "walk";
    let expose = e::enum_(if pedestrian { "movement" } else { "door" }, access::SET, ["PRESS"])
        .with_property(property)
        .with_homeassistant(#{ icon: if pedestrian { "mdi:walk" } else { "mdi:gate" } })
        .with_label(if pedestrian { "Pedestrian gate" } else { "Full gate" })
        .with_description(if pedestrian {
            "Pedestrian gate pulse (TX/RX board: S2, GPIO23). Firmware enforces pulse timing and the shared cooldown."
        } else {
            "Full gate pulse (TX/RX board: S1, GPIO24). Firmware enforces pulse timing and the shared cooldown."
        });
    extend(#{
        // the pedestrian pulse only for a device with its endpoint (and for the dummy device)
        exposes: if pedestrian {
            |device, options| if is_dummy_device(device) || device.get_endpoint(endpoint_id) != () { [expose] } else { [] }
        } else {
            [expose]
        },
        to_zigbee: [#{ key: [property], convert_set: |key, value, meta| {
            if value != "PRESS" { throw `${property} must be PRESS`; }
            if meta.device.get_endpoint(endpoint_id) == () { throw "WALK requires firmware 1.7.0 and a fresh interview"; }
            [zcl::command("genOnOff", "on", #{}, #{ endpoint: endpoint_id, disable_default_response: true })]
        } }],
        configure: [zcl::for_endpoints([endpoint_id], [md_gate_disable_reporting("genOnOff", endpoint_id)])],
    })
}

// mdGatePulseDuration: m.numeric of genAnalogOutput presentValue on endpoint 4, its expose named
// "duration" (frontend icons use the name) with the property pulse_duration. A write publishes
// the device's readback, not the value written.
fn md_gate_pulse_duration() {
    extend(#{
        exposes: [
            e::numeric("duration", access::ALL).with_property("pulse_duration")
                .with_label("Pulse duration").with_unit("ms").with_value_min(0).with_value_max(1000).with_value_step(1)
                .with_description("Relay pulse duration, saved on device. Zero disables pulses. Changing this does not activate the relay")
                .with_category("config").with_homeassistant(#{ icon: "mdi:timer-outline" }),
        ],
        from_zigbee: [#{ cluster: "genAnalogOutput", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            let v = msg.data.presentValue;
            // `Number.isFinite(v)`
            let finite = type_of(v) == "i64" || type_of(v) == "f64" && !v.is_nan() && !v.is_infinite();
            if msg.endpoint != 4 || !finite { return; }
            #{ pulse_duration: v }
        } }],
        to_zigbee: [#{ key: ["pulse_duration"],
            convert_set: |key, value, meta| {
                if (type_of(value) != "i64" && (type_of(value) != "f64" || value.fraction() != 0.0)) || value < 0 || value > 1000 {
                    throw "pulse_duration must be 0..1000 ms in 1 ms steps";
                }
                [
                    zcl::write("genAnalogOutput", [["presentValue", value]], #{ endpoint: 4 }),
                    zcl::wait(250),
                    zcl::read("genAnalogOutput", ["presentValue"], #{ endpoint: 4 }),
                ]
            },
            convert_get: |key, meta| [zcl::read("genAnalogOutput", ["presentValue"], #{ endpoint: 4 })] }],
        configure: [zcl::for_endpoints([4], [
            md_gate_disable_reporting("genAnalogOutput", 4),
            zcl::read("genAnalogOutput", ["presentValue"], #{ endpoint: 4 }),
        ])],
    })
}

// the `open` contact of mdGateReadContacts, unless there is one sensor
fn md_gate_read_open(values) {
    zcl::read_then(zcl::read("genBinaryInput", ["presentValue"], #{ endpoint: 3 }), |read, meta| {
        let value = md_gate_contact_value(read.presentValue);
        if value != () { values.open = value; }
        store_put(meta, "md_gate_contacts", values);
        [zcl::publish_state(md_gate_state_for(meta))]
    })
}

// mdGateGatePosition: the gate state from the limit contacts, and the number of sensors (kept in
// device.meta)
fn md_gate_gate_position() {
    extend(#{
        from_zigbee: [#{ cluster: "genBinaryInput", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            let value = md_gate_contact_value(msg.data.presentValue);
            let key = if msg.endpoint == 2 { "closed" } else if msg.endpoint == 3 { "open" } else { () };
            if key == () || value == () { return; }
            let contacts = store_get(meta, "md_gate_contacts", #{});
            contacts[key] = value;
            store_put(meta, "md_gate_contacts", contacts);
            md_gate_state_for(meta)
        } }],
        to_zigbee: [
            #{ key: ["sensor_mode"],
                convert_set: |key, value, meta| {
                    if type_of(value) != "string" || !["one", "two"].contains(value) { throw "sensor_mode must be one or two"; }
                    store_clear(meta, "md_gate_contacts");
                    // the mode is local metadata: fresh contact reports update the position
                    #{ actions: [zcl::set_device_meta("mdGateSensorMode", value)], state: #{ sensor_mode: value, gate_state: "unknown" } }
                },
                convert_get: |key, meta| [zcl::publish_state(md_gate_state_for(meta))] },
            // mdGateReadContacts: both reads complete before the combined result is published (meta.publish)
            #{ key: ["gate_state"], convert_get: |key, meta| {
                let one = md_gate_mode(meta.device) == "one";
                [zcl::read_then(zcl::read("genBinaryInput", ["presentValue"], #{ endpoint: 2 }), |read, meta| {
                    let values = #{};
                    let value = md_gate_contact_value(read.presentValue);
                    if value != () { values.closed = value; }
                    if one {
                        store_put(meta, "md_gate_contacts", values);
                        return [zcl::publish_state(md_gate_state_for(meta))];
                    }
                    [md_gate_read_open(values)]
                })]
            } },
        ],
        exposes: [
            e::enum_("door_state", access::STATE_GET, ["open", "closed", "intermediate", "sensor_error", "unknown"])
                .with_property("gate_state")
                .with_homeassistant(#{ icon: "mdi:gate" })
                .with_label("Gate state")
                .with_description("One sensor: open means not at the closed limit. Two sensors: intermediate means neither limit is active; sensor_error means both are active."),
            e::enum_("mode", access::ALL, ["one", "two"])
                .with_property("sensor_mode")
                .with_homeassistant(#{ icon: "mdi:counter" })
                .with_label("Sensor count")
                .with_category("config")
                .with_description("Number of limit sensors. One uses only the closed limit; two uses both limits. Stored in Zigbee2MQTT, default one."),
        ],
    })
}

// mdGateLimitContact: m.binary of genBinaryInput presentValue on its endpoint, exposed as a
// contact with the property `name`
fn md_gate_limit_contact(name, endpoint_id) {
    extend(#{
        exposes: [
            e::binary("contact", access::STATE_GET, true, false)
                .with_property(name)
                .with_label(if name == "closed" { "Closed limit" } else { "Open limit" })
                .with_description(`${name} limit contact (TX/RX board: GPIO${if name == "closed" { 0 } else { 1 }}, dry contact to GND)`),
        ],
        from_zigbee: [#{ cluster: "genBinaryInput", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            let value = md_gate_contact_value(msg.data.presentValue);
            if msg.endpoint != endpoint_id || value == () { return; }
            let state = #{};
            state[name] = value;
            state
        } }],
        to_zigbee: [#{ key: [name], convert_get: |key, meta| [zcl::read("genBinaryInput", ["presentValue"], #{ endpoint: endpoint_id })] }],
        configure: [
            zcl::bind("genBinaryInput", #{ endpoint: endpoint_id }),
            md_gate_disable_reporting("genBinaryInput", endpoint_id),
            zcl::read("genBinaryInput", ["presentValue"], #{ endpoint: endpoint_id }),
        ],
    })
}

device(#{
    zigbee_model: ["MD-GATE-ZB1"],
    model: "MD-GATE-ZB1",
    vendor: "MakeDIY",
    description: "Gate controller with main and optional pedestrian pulse and one or two limit contacts",

    extend: [
        md_gate_gate_pulse("pulse", 1),
        md_gate_gate_pulse("walk", 5),
        md_gate_pulse_duration(),
        md_gate_gate_position(),
        md_gate_limit_contact("closed", 2),
        md_gate_limit_contact("open", 3),
    ],
});
