// Perenio PECMS01 — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/perenio.ts, "PECMS01").

device(#{
    fingerprint: [
        #{ model_id: "ZHA-PirSensor", manufacturer_name: "LDS" },
    ],
    model: "PECMS01",
    vendor: "Perenio",
    description: "Motion sensor",
    ota: true,

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::battery(), fz::ias_occupancy_alarm_1()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
