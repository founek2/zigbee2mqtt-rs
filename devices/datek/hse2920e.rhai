// Datek HSE2920E — Door/window sensor
// Port of the zigbee-herdsman-converters definition (src/devices/datek.ts, "HSE2920E").

device(#{
    zigbee_model: ["Door/Window Sensor"],
    model: "HSE2920E",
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
