// Aqara DS-K02D/DS-K02E — Aqara Shutter Switch H2 EU
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "DS-K02D/DS-K02E").

// lumiAqaraH2EuShutterSwitchAction: only the wireless buttons (endpoints 3 and 4) have actions
// (https://github.com/Koenkk/zigbee2mqtt/issues/33045)
fn shutter_switch_action() {
    let actions = [];
    for action in ["hold", "single", "double", "release"] {
        actions.push(action + "_top_wireless_button");
        actions.push(action + "_bottom_wireless_button");
    }
    extend(#{
        exposes: [e::action(actions)],
        from_zigbee: [#{
            cluster: "genMultistateInput", types: ["attributeReport"],
            convert: |msg, meta| {
                let button = switch msg.endpoint { 3 => "top_wireless_button", 4 => "bottom_wireless_button" };
                let action = switch msg.data.presentValue { 0 => "hold", 1 => "single", 2 => "double", 255 => "release" };
                if button == () || action == () { return (); }
                #{ action: `${action}_${button}` }
            },
        }],
    })
}

device(#{
    zigbee_model: ["lumi.switch.aeu003"],
    model: "DS-K02D/DS-K02E",
    vendor: "Aqara",
    description: "Aqara Shutter Switch H2 EU",
    version: "0.0.2",
    override_ha_discovery_payload: |payload, options| {
        if js_truthy(payload.position_topic) && js_truthy(payload.set_position_topic) { payload.device_class = "shutter"; }
        payload
    },
    ota: true,

    extend: [
        lumi::manu_specific_cluster(),
        shutter_switch_action(),
        lumi::zigbee_ota(),
        device_endpoints(#{ endpoints: [["top_wireless_button", 3], ["bottom_wireless_button", 4]], multi_endpoint_skip: ["energy", "position", "state", "tilt"] }),
        electricity_meter(#{ cluster: "metering", power: false, energy: #{ divisor: 1000 } }),
        window_covering(#{ controls: ["lift"], cover_inverted: true, configure_reporting: true }),
        binary(#{ name: "multi_click", cluster: "manuSpecificLumi", attribute: #{ id: 646, type: 32 }, value_on: [true, 2], value_off: [false, 1], description: "Multi-click mode for top wireless button", access: "ALL", entity_category: "config", manufacturer_code: 4447, endpoint_name: "top_wireless_button" }),
        binary(#{ name: "multi_click", cluster: "manuSpecificLumi", attribute: #{ id: 646, type: 32 }, value_on: [true, 2], value_off: [false, 1], description: "Multi-click mode for bottom wireless button", access: "ALL", entity_category: "config", manufacturer_code: 4447, endpoint_name: "bottom_wireless_button" }),
    ],

    configure: [
        // An active reporting replayed stale actions every hour: 0xffff switches it off, the
        // button presses are reported by the firmware on its own
        // (https://github.com/Koenkk/zigbee2mqtt/issues/32059)
        zcl::bind("manuSpecificLumi", #{ endpoint: 3 }),
        zcl::bind("genMultistateInput", #{ endpoint: 3 }),
        zcl::report("genMultistateInput", "presentValue", 0, 65535, 1, #{ endpoint: 3 }),
        zcl::read("manuSpecificLumi", [0x0286], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 3 }),
        zcl::bind("manuSpecificLumi", #{ endpoint: 4 }),
        zcl::bind("genMultistateInput", #{ endpoint: 4 }),
        zcl::report("genMultistateInput", "presentValue", 0, 65535, 1, #{ endpoint: 4 }),
        zcl::read("manuSpecificLumi", [0x0286], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 4 }),
    ],
});
