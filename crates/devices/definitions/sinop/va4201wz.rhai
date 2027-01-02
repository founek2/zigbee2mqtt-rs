// Sinopé VA4201WZ — Zigbee smart water valve (1")
// Port of the zigbee-herdsman-converters definition (src/devices/sinope.ts, "VA4201WZ").

device(#{
    // "VA4201ZB": from ZHA (zhaquirks/sinope/switch.py, zha-quirks 2.6.0), not in zigbee2mqtt.
    zigbee_model: ["VA4201WZ", "VA4201ZB"],
    model: "VA4201WZ",
    vendor: "Sinopé",
    description: "Zigbee smart water valve (1\")",

    exposes: [
        e::binary("state", access::ALL, "OPEN", "CLOSE").with_description("Valve state if open or closed"),
        e::numeric("position", access::ALL).with_description("Position of the valve").with_value_min(0).with_value_max(100),
        e::battery_low(),
        e::battery(),
    ],

    from_zigbee: [fz::cover_position_via_brightness(), fz::cover_state_via_onoff(), fz::battery()],
    to_zigbee: [tz::cover_via_brightness()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::brightness(#{ endpoint: 1 }),
    ],
});
