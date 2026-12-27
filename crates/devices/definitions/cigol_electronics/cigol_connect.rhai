// Cigol Electronics Cigol Connect — Zigbee interface module for LK IHC installations
// Port of the zigbee-herdsman-converters definition (src/devices/cigol.ts, "Cigol Connect").
// The hardware variants differ in which input and output endpoints they have; the exposes, the
// endpoint names and configure follow the device's endpoints.

const INPUTS = [1, 2, 3, 4, 5, 6, 7, 8, 11, 12, 13, 14, 15, 16, 17, 18, 31, 32, 33, 34, 35, 36, 37, 38, 41, 42, 43, 44, 45, 46, 47, 48];
const OUTPUTS = [21, 22, 23, 24, 25, 26, 27, 28, 51, 52, 53, 54, 55, 56, 57, 58];

fn has_endpoint(device, id) { device.get_endpoint(id) != () }

device(#{
    zigbee_model: ["CIGOL_CONNECT"],
    model: "Cigol Connect",
    vendor: "Cigol Electronics",
    description: "Zigbee interface module for LK IHC installations",
    ota: true,
    multi_endpoint: true,

    endpoints: |device| {
        let map = #{};
        for id in global::INPUTS + global::OUTPUTS { if has_endpoint(device, id) { map[`${id}`] = id; } }
        map
    },

    exposes: |device, options| {
        if is_dummy_device(device) {
            return [e::binary("state", access::STATE_SET, "ON", "OFF").with_description("Output state")];
        }
        let out = [];
        for id in global::INPUTS {
            if has_endpoint(device, id) {
                let label = if id < 30 { `Input A-${id}` } else { `Input B-${id - 30}` };
                out.push(e::enum_("input", access::ALL, ["off", "single", "double", "hold"])
                    .with_description(`${label} (Off, Single, Double, Hold)`).with_label(label).with_endpoint(`${id}`));
            }
        }
        for id in global::OUTPUTS {
            if has_endpoint(device, id) {
                let label = if id < 50 { `Output A-${id - 20}` } else { `Output B-${id - 50}` };
                out.push(e::binary("state", access::ALL, "ON", "OFF").with_description(`Output ${id}`).with_label(label).with_endpoint(`${id}`));
            }
        }
        for id in global::INPUTS {
            if has_endpoint(device, id) {
                let label = if id < 30 { `A-${id}` } else { `B-${id - 30}` };
                out.push(e::enum_("switch_action", access::ALL, ["off", "on", "toggle"])
                    .with_description("Select what activating the input should do: Turn Off, Turn On, or Toggle")
                    .with_label(`Activation function for input ${label}`).with_endpoint(`${id}`));
            }
        }
        out
    },

    from_zigbee: [
        #{ cluster: "genMultistateInput", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let payload = #{};
               payload[`input_${msg.endpoint}`] = get_from_lookup(msg.data.presentValue, #{ "0": "off", "1": "single", "2": "double", "4": "hold" }, "off");
               payload
           } },
        #{ cluster: "genOnOff", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let payload = #{};
               if "onOff" in msg.data { payload[`state_${msg.endpoint}`] = if js_truthy(msg.data.onOff) { "ON" } else { "OFF" }; }
               payload
           } },
        #{ cluster: "genOnOffSwitchCfg", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let payload = #{};
               if "switchActions" in msg.data {
                   payload[`switch_action_${msg.endpoint}`] = get_from_lookup(msg.data.switchActions, #{ "0": "on", "1": "off", "2": "toggle" }, "off");
               }
               payload
           } },
    ],

    to_zigbee: [
        #{ key: ["state"],
           convert_set: |key, value, meta| {
               let state = js_string(value).to_lower();
               if !(state == "on" || state == "off" || state == "toggle") { throw `Invalid state value: ${js_string(value)}`; }
               #{ actions: [zcl::command("genOnOff", state, #{})], state: #{ state: state.to_upper() } }
           },
           convert_get: |key, meta| [zcl::read("genOnOff", ["onOff"])] },
        #{ key: ["switch_action"],
           convert_set: |key, value, meta| {
               if type_of(value) != "string" {
                   throw `Invalid switch action payload: ${json_stringify(value)}. Expected a string value: off, on, toggle`;
               }
               // getFromLookup without a default throws for an unknown key
               let v = get_from_lookup(value.to_lower(), [["on", 0], ["off", 1], ["toggle", 2]]);
               #{ actions: [zcl::write("genOnOffSwitchCfg", [["switchActions", v]]), zcl::read("genOnOffSwitchCfg", ["switchActions"])], state: #{} }
           },
           convert_get: |key, meta| [zcl::read("genOnOffSwitchCfg", ["switchActions"])] },
    ],

    configure: [
        zcl::computed(|meta| {
            let actions = [];
            for id in global::INPUTS {
                if meta.device.get_endpoint(id) == () { continue; }
                let o = #{ endpoint: id };
                actions.push(zcl::attempt([
                    zcl::bind("genMultistateInput", o),
                    zcl::report("genMultistateInput", "presentValue", 0, 0, 1, o),
                ], [zcl::warn(`Failed configuring input endpoint ${id}: {error}`)]));
                actions.push(zcl::read("genMultistateInput", ["presentValue"], o));
                actions.push(zcl::read("genOnOffSwitchCfg", ["switchActions"], o));
            }
            for id in global::OUTPUTS {
                if meta.device.get_endpoint(id) == () { continue; }
                let o = #{ endpoint: id };
                actions.push(zcl::attempt([
                    zcl::bind("genOnOff", o),
                    zcl::report("genOnOff", "onOff", 5, 300, 1, o),
                ], [zcl::warn(`Failed configuring output endpoint ${id}: {error}`)]));
                actions.push(zcl::read("genOnOff", ["onOff"], o));
            }
            actions
        }),
    ],
});
