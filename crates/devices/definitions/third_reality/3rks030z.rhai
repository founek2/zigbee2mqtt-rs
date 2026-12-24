// Third Reality 3RKS030Z — Smart Scale
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RKS030Z").
//
// The weight arrives as the custom cluster's `readWeight` (herdsman also takes the attribute ID
// as a key, `data["1"]`, for a report the cluster doesn't decode); each button is a command of
// the cluster sent to endpoint 1.

// `fzLocal.scale_weight`: grams, and pounds + ounces (`toFixed(2)` read back as a number)
fn scale_weight(msg) {
    let data = msg.data;
    let gram = if data.readWeight != () {
        data.readWeight
    } else if data["1"] != () {
        js_number(data["1"])
    } else {
        ()
    };
    if gram == () {
        return #{};
    }
    let total_ounces = gram / 28.3495;
    let pound = (total_ounces / 16.0).floor();
    let ounce = js_parse_float(to_fixed(total_ounces % 16.0, 2));
    #{ weight: gram, weight_pound_ounce: `${js_string(pound)}lb ${js_string(ounce)}oz` }
}

// a button: the command on endpoint 1, and its state
fn button(key, command, state) {
    #{ key: [key],
       convert_set: |key, value, meta| {
           let s = #{};
           s[key] = state;
           #{ actions: [zcl::command("3rScaleSensorcluster", command, #{}, #{ endpoint: 1 })], state: s }
       } }
}

device(#{
    zigbee_model: ["3RKS030Z"],
    model: "3RKS030Z",
    vendor: "Third Reality",
    description: "Smart Scale",
    disable_action_group: true,
    ota: true,

    exposes: [
        e::numeric("weight", access::STATE).with_unit("g").with_description("Current weight (gram)"),
        e::text("weight_pound_ounce", access::STATE).with_description("Weight (pound + ounce)"),
        e::enum_("reset_button", access::SET, ["RESET"]).with_description("Reset weight (tare)"),
        e::enum_("start_report_button", access::SET, ["START"]).with_description("Start auto weight reporting"),
        e::enum_("stop_report_button", access::SET, ["STOP"]).with_description("Stop auto weight reporting"),
        e::text("set_weight_button", access::SET).with_description("Manually set weight (input number, unit: gram)"),
        e::enum_("convert_gram_to_pound_ounce", access::SET, ["CONVERT"]).with_description("Manually trigger gram to pound/ounce conversion"),
    ],

    from_zigbee: [
        #{ cluster: "3rScaleSensorcluster", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| scale_weight(msg) },
    ],
    to_zigbee: [
        button("reset_button", "reset", "RESET_INITIATED"),
        button("start_report_button", "startReport", "START_REPORT_INITIATED"),
        button("stop_report_button", "stopReport", "STOP_REPORT_INITIATED"),
        #{ key: ["set_weight_button"],
           convert_set: |key, value, meta| #{
               actions: [zcl::command("3rScaleSensorcluster", "setWeight", #{ uint: js_number(value) }, #{ endpoint: 1 })],
               state: #{ set_weight_button: "SET_WEIGHT_INITIATED" },
           } },
        button("convert_gram_to_pound_ounce", "convertGramToPoundOunce", "CONVERT_INITIATED"),
    ],

    extend: [
        battery(),
        custom_cluster("3rScaleSensorcluster", 65292, #{ "readWeight": #{ id: 1, type: 41 }, "attr2": #{ id: 2, type: 41 }, "attr3": #{ id: 3, type: 32 }, "attr4": #{ id: 4, type: 32 }, "attr5": #{ id: 5, type: 41 } }, #{ commands: #{ "reset": #{ id: 0, parameters: [] }, "startReport": #{ id: 1, parameters: [] }, "stopReport": #{ id: 2, parameters: [] }, "setWeight": #{ id: 3, parameters: [#{ "name": "uint", "type": 32 }] }, "convertGramToPoundOunce": #{ id: 4, parameters: [] } } }),
    ],

    configure: [
        zcl::bind("3rScaleSensorcluster", #{ endpoint: 1 }),
        zcl::report("3rScaleSensorcluster", [#{ attribute: #{ id: 1, type: "int16" }, min: 0, max: 3600, change: 1 }], #{ endpoint: 1 }),
    ],
});
