// ADEO 83633204 — 1-key remote control
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "83633204").

device(#{
    zigbee_model: ["ZB-Remote-D0001"],
    model: "83633204",
    vendor: "ADEO",
    description: "1-key remote control",

    exposes: [
        e::action(["single", "double", "hold"]),
        e::battery(),
    ],

    from_zigbee: [#{ cluster: "65024", types: ["raw"],
           convert: |msg, meta| #{ action: switch msg.data.raw.byte(6) { 1 => "single", 2 => "double", 3 => "hold", _ => "undefined" } } }, fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
