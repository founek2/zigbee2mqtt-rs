// Datek HSE2936T — Door/window sensor
// Port of the zigbee-herdsman-converters definition (src/devices/datek.ts, "HSE2936T").

device(#{
    zigbee_model: ["Contact Switch"],
    model: "HSE2936T",
    vendor: "Datek",
    description: "Door/window sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
        e::temperature(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::ias_contact_alarm_1_report(), fz::temperature(), fz::ias_enroll()],

    configure: [
        zcl::bind("ssIasZone", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::read("ssIasZone", ["iasCieAddr", "zoneState", "zoneId"], #{ endpoint: 1 }),
    ],
});
