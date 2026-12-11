// ShinaSystem GCM-300Z — SiHAS gas valve
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "GCM-300Z").

device(#{
    zigbee_model: ["GCM-300Z"],
    model: "GCM-300Z",
    vendor: "ShinaSystem",
    description: "SiHAS gas valve",
    ota: true,

    exposes: [
        e::binary("gas_valve_state", access::ALL, "OPEN", "CLOSE").with_description("Valve state if open or closed"),
        e::battery(),
    ],

    from_zigbee: [extend(#{ from_zigbee: [#{ cluster: "genOnOff", types: ["attributeReport", "readResponse"], convert: |msg, meta| if msg.data.onOff != () { #{ gas_valve_state: if msg.data.onOff == 1 { "OPEN" } else { "CLOSE" } } } }], responders: [#{ cluster: "genOnOff", types: ["attributeReport", "readResponse"], respond: |msg, meta| if msg.data.onOff != () { [zcl::read("genOnOff", [0x9007], #{ endpoint: 1 })] } else { [] } }] }), fz::battery()],
    to_zigbee: [#{ key: ["gas_valve_state"], convert_set: |key, value, meta| { let state = get_from_lookup(value, [["CLOSE", "off"]]); #{ actions: [zcl::command("genOnOff", state, #{})], state: #{ gas_valve_state: value } } }, convert_get: |key, meta| [zcl::read("genOnOff", ["onOff"])] }],

    extend: [
        numeric(#{ name: "close_timeout", cluster: "genOnOff", attribute: #{ id: 36870, type: 33 }, description: "Set the default closing time when the gas valve is open.", value_min: 1, value_max: 540, value_step: 1, unit: "min", scale: 60, reporting: #{ min: 0, max: "1_HOUR", change: 1 } }),
        numeric(#{ name: "close_remain_timeout", cluster: "genOnOff", attribute: #{ id: 36871, type: 33 }, description: "Set the time or remaining time until the gas valve closes.", value_min: 0, value_max: 540, value_step: 1, unit: "min", scale: 60, reporting: #{ min: 0, max: "30_MINUTES", change: 1 } }),
        enum_lookup(#{ name: "volume", lookup: [["voice", 1], ["high", 2], ["low", 3]], cluster: "genOnOff", attribute: #{ id: 36872, type: 32 }, description: "Values observed are `1` (voice), `2` (high) or `3` (low).", reporting: #{ min: 0, max: "1_HOUR", change: 1 } }),
        enum_lookup(#{ name: "overheat_mode", lookup: [["normal", 0], ["overheat", 1]], cluster: "genOnOff", attribute: #{ id: 36869, type: 32 }, description: "Temperature overheating condition.", reporting: #{ min: 0, max: "1_HOUR", change: 1 }, access: "STATE_GET" }),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 7200, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::wait(300),
        zcl::read("genOnOff", ["onOff"], #{ endpoint: 1 }),
    ],
});
