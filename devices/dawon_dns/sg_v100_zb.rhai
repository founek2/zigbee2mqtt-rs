// Dawon DNS SG-V100-ZB — IOT remote control smart gas lock
// Port of the zigbee-herdsman-converters definition (src/devices/dawon_dns.ts, "SG-V100-ZB").

device(#{
    zigbee_model: ["SG-V100-ZB"],
    model: "SG-V100-ZB",
    vendor: "Dawon DNS",
    description: "IOT remote control smart gas lock",

    exposes: [
        e::battery(),
        e::switch_(),
    ],

    from_zigbee: [fz::on_off(), fz::battery()],
    to_zigbee: [#{ key: ["state"],
           // the valve can only be closed
           convert_set: |key, value, meta| {
               assert_string(value, key);
               let state = value.to_lower();
               if state != "off" { throw `'${state}' not allowed, choose between: off`; }
               [zcl::command("genOnOff", state, #{})]
           },
           convert_get: |key, meta| [zcl::read("genOnOff", ["onOff"])] }],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
