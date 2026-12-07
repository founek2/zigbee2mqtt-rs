// JetHome WS7 — 3-ch battery discrete input module
// Port of the zigbee-herdsman-converters definition (src/devices/jethome.ts, "WS7").

device(#{
    fingerprint: [
        #{ model_id: "WS7", manufacturer_name: "JetHome" },
    ],
    model: "WS7",
    vendor: "JetHome",
    description: "3-ch battery discrete input module",
    ota: true,
    endpoints: #{ in1: 1, in2: 2, in3: 3 },
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::action(["release_in1", "single_in1", "double_in1", "hold_in1", "release_in2", "single_in2", "double_in2", "hold_in2", "release_in3", "single_in3", "double_in3", "hold_in3"]),
    ],

    from_zigbee: [fz::battery(), #{ cluster: "genMultistateInput", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let action = get_from_lookup(msg.data.presentValue, #{
                   "0": "release", "1": "single", "2": "double", "3": "triple", "4": "hold",
                   "256": "release", "257": "single", "258": "double", "259": "triple", "260": "hold",
                   "512": "release", "513": "single", "514": "double", "515": "triple", "516": "hold",
                   "1024": "release", "1025": "single", "1026": "double", "1027": "triple", "1028": "hold",
               });
               #{ action: postfix_with_endpoint_name(action, msg, meta) }
           } }],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
