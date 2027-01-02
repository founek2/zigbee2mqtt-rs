// Sercomm SZ-WTD02N — Water leak detector
// Not in zigbee-herdsman-converters 26.139.0. From ZHA's quirk zhaquirks/sercomm/flood_sensor.py
// (zha-quirks 2.6.0): IAS water leak on endpoint 1, the battery percentage from its voltage
// (2.1 to 3.2 V).

device(#{
    zigbee_model: ["SZ-WTD02N_SF"],
    model: "SZ-WTD02N",
    vendor: "Sercomm",
    description: "Water leak detector",

    exposes: [
        e::water_leak(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1(), fz::battery(#{ voltage_to_percentage: #{ min: 2100, max: 3200 } })],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::battery_voltage(#{ endpoint: 1 }),
    ],
});
