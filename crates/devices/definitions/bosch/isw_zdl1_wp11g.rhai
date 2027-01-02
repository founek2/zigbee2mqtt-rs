// Bosch ISW-ZDL1-WP11G — Motion sensor (dual technology)
// Not in zigbee-herdsman-converters 26.139.0. From ZHA's quirk zhaquirks/bosch/isw_zdl1_wp11g.py
// (zha-quirks 2.6.0): IAS motion, temperature and battery on endpoint 5, as Bosch's ISW-ZPR1-WP13
// (whose definition this follows), with the battery between 3 and 6 V.

device(#{
    zigbee_model: ["ISW-ZDL1-WP11G"],
    model: "ISW-ZDL1-WP11G",
    vendor: "Bosch",
    description: "Motion sensor (dual technology)",

    exposes: [
        e::temperature(),
        e::battery(),
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::temperature(), fz::battery(#{ voltage_to_percentage: #{ min: 3000, max: 6000 } }), fz::ias_occupancy_alarm_1()],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 5 }),
        zcl::bind("genPowerCfg", #{ endpoint: 5 }),
        reporting::temperature(#{ endpoint: 5 }),
        reporting::battery_voltage(#{ endpoint: 5 }),
    ],
});
