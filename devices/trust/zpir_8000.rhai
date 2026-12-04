// Trust ZPIR-8000 — Motion Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/trust.ts, "ZPIR-8000").

device(#{
    fingerprint: [
        #{ model_id: "VMS_ADUROLIGHT", manufacturer_name: "Trust International B.V.\u0000" },
        #{ model_id: "VMS_ADUROLIGHT", manufacturer_name: "Trust International B.V." },
    ],
    model: "ZPIR-8000",
    vendor: "Trust",
    description: "Motion Sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_2(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
