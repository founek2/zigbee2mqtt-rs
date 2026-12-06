// Iris 27087-03 — Hose faucet water timer
// Port of the zigbee-herdsman-converters definition (src/devices/iris.ts, "27087-03").

device(#{
    zigbee_model: ["HT8-ZB"],
    model: "27087-03",
    vendor: "Iris",
    description: "Hose faucet water timer",

    exposes: [
        e::switch_(),
        e::battery(),
    ],

    from_zigbee: [fz::on_off(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
