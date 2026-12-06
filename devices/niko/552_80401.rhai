// Niko 552-80401 — Wireless motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/niko.ts, "552-80401").

device(#{
    zigbee_model: ["Connectable motion sensor,Zigbee"],
    model: "552-80401",
    vendor: "Niko",
    description: "Wireless motion sensor",
    ota: true,

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1(), fz::battery(#{ voltage_to_percentage: "3V_2100" })],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
