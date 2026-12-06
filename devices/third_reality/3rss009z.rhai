// Third Reality 3RSS009Z — Smart switch Gen3
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RSS009Z").

device(#{
    zigbee_model: ["3RSS009Z"],
    model: "3RSS009Z",
    vendor: "Third Reality",
    description: "Smart switch Gen3",
    ota: true,

    exposes: [
        e::switch_(),
        e::battery(),
        e::battery_voltage(),
    ],

    from_zigbee: [fz::on_off(), fz::battery()],
    to_zigbee: [tz::on_off(), tz::ignore("transition")],

    extend: [
        custom_cluster("3rSwitchGen3SpecialCluster", 65282, #{ "onToOffDelay": #{ id: 1, type: 33, manufacturer_code: 4659 }, "offToOnDelay": #{ id: 2, type: 33, manufacturer_code: 4659 } }, #{ manufacturer_code: 4659 }),
    ],

    configure: [
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::set_power_source("Battery"),
    ],
});
