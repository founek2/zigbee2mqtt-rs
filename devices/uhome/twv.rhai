// UHome TWV — Smart valve
// Port of the zigbee-herdsman-converters definition (src/devices/uhome.ts, "TWV").

device(#{
    fingerprint: [
        #{ model_id: "TWV", manufacturer_name: "UHome" },
    ],
    model: "TWV",
    vendor: "UHome",
    description: "Smart valve",
    ota: true,

    exposes: [
        e::battery(),
        e::switch_(),
    ],

    from_zigbee: [fz::on_off(), fz::battery()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
