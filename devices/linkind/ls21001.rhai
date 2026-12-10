// Linkind LS21001 — Water leak sensor
// Port of the zigbee-herdsman-converters definition (src/devices/linkind.ts, "LS21001").

device(#{
    zigbee_model: ["A001082"],
    model: "LS21001",
    vendor: "Linkind",
    description: "Water leak sensor",

    exposes: [
        e::water_leak(),
        e::battery_low(),
        e::battery(),
        e::enum_("alert_behaviour", access::STATE_SET, ["siren_led", "siren", "led", "nothing"]).with_description("Controls behaviour of led/siren on alarm"),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1(), fz::battery()],
    to_zigbee: [#{ key: ["alert_behaviour"],
           // manufacturer LEEDARSON_LIGHTING_CO_LTD
           convert_set: |key, value, meta| {
               let mode = get_from_lookup(value, [["siren_led", 3], ["siren", 2], ["led", 1], ["nothing", 0]]);
               #{ actions: [zcl::write("genBasic", 16394, "uint8", mode, #{ manufacturer_code: 4456, disable_default_response: true })],
                  state: #{ alert_behaviour: value } }
           } }],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
