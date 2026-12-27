// SmartThings IM6001-MTP01 — Motion sensor (2018 model)
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "IM6001-MTP01").

device(#{
    zigbee_model: ["motion"],
    model: "IM6001-MTP01",
    vendor: "SmartThings",
    description: "Motion sensor (2018 model)",

    exposes: [
        e::temperature(),
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::temperature(), fz::ias_occupancy_alarm_1(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1 }),
        reporting::battery_voltage(#{ endpoint: 1 }),
    ],
});
